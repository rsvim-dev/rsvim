# Rsvim 项目深度 Review

> - **评审对象**：`rsvim-dev/rsvim` @ `0634d45`（分支 `arch2`，工作区干净）。这是**第二轮**评审：第一轮基于 `27c7d2c`（2026-11-29），此后 `arch2` 只新增了文档、skill 和 `.gitignore` 改动（`c25697b`、`0634d45`），**`rsvim_core` / `rsvim_cli` / `src/*.ts` 的代码没有变化**，所以第一轮的行号全部仍然有效；本轮重新核对了每一条的行号，补充了新发现，并增加了对 `DEVELOPMENT.md` 新规范的符合度检查。
> - **评审日期**：2026-11-30
> - **参照物**：
>   - `~/github` 下四个 JS runtime 的源码：`nodejs/node`、`denoland/deno`、`aalykiot/dune`、`awslabs/llrt`（另含 `saghul/txiki.js`）；rquickjs 0.14.0 源码（`~/.cargo/registry/.../rquickjs-core-0.14.0`）。
>   - `rsvim-dev/rfc/Investigation/` 下三篇调研：`js-engine.md`、`js-runtime-event-loop.md`、`js-runtime-modules.md`（rfc 仓库最后一次提交是 `d0d3e7a`，2026-10-27，两轮评审之间没有变化）。
>   - `rsvim-dev/rfc/` 下 RFC 0~6。
> - **方法**：通读全部非测试代码（约 2.4 万行 Rust + 3.7k 行 TS），并按三篇调研的框架（engine 契约 / 调度与退出 / 模块管理）逐项对照。关键结论都用**可执行的证据**核实过：在临时 git worktree 里写了 probe 测试，在隔离的 pty 里跑了真实二进制，在 `0634d45` 上跑了完整测试套件（`cargo nextest run --workspace --no-fail-fast`：722 个测试，709 通过，13 失败）。JS binding / TS、ui / state 两块由并行的子评审完成，我抽查后合入；buf / syntax 的子评审前两次因 API 错误中断，第三次完成：B1、B3、B4、B5 由我亲自核对，B2、B6–B17 由子评审**读代码**核对（没有重跑 repro，机制和行号以代码为准，B2 / B6 的 repro 沿用第一轮），其中 B13、B14、B19–B21 的关键行我又自己看了一遍；JS 核心（runtime / ops / timers / loader / command）、事件循环、CLI 和工程（CI / 构建 / 依赖 / 规范）由我本人完成。
> - **严重度**：**Critical** = 崩溃 / 数据丢失 / 核心功能不可用；**High** = 用户可触发的错误行为或明显的安全边界问题；**Medium** = 规范偏差、资源泄漏、可维护性风险；**Low** = 风格、文档、清理。


> - **源码引用更新**：对照 `0634d45..f1d8144` 的提交，当前实现的代码位置以 `f1d8144` 为准。历史测试输出和崩溃栈保留当时的名称及行号。
---

## 0. TL;DR

`arch2` 的核心设计（`JsRuntime` 唯一入口 + Deno 式 `OpTable` + 运行时拥有的定时器表 + 无偏 `select!` 事件循环）**方向正确，比 V8 时代简单得多**。按调研 `js-runtime-event-loop.md` §9 的七条标准衡量，它是五个参照 runtime 之外又一种干净的实现。问题主要不在架构，而在 **V8 → QuickJS 迁移的收尾质量**：迁移弄丢了关键行为（相对 import 全挂、`import.meta` 变成空对象），测试套件在 `0634d45` 上是红的，而 CI 只在 `main` 上跑，所以没人发现。编辑器核心（buf / ui）另有一批与迁移无关、更早就存在的崩溃和渲染问题（C3、C5–C8、H8–H11），其中 **C3 在任意尺寸的终端里按 `:` 再按 `←` 就会崩溃**，影响每一个用户。

**必须先修的（按优先级）：**

| #   | 严重度   | 问题                                                                                                                                                                                                                                                                 | 位置                                                                                                            | 证据                                                                                                                                 |
| --- | -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| C1  | Critical | **相对 import 全部失败**：`rsvim.js` 里写 `import "./util.js"` 就解析失败。迁移时丢了 `maybe_parent(base)`，导致把模块**文件路径**当成**目录**传给 oxc_resolver                                                                                                      | `js/module/fs_loader.rs:132-138`                                                                                       | 原评审的 `module_map_tests`（现 `js/module/fs_loader_tests.rs`）有 7 个直接因此失败（另有 2 个 `import.meta`、2 个错误文案漂移，见 §1.2）；probe E                        |
| C2  | Critical | **异步 fs 操作与 `close()` 竞态 → 后台线程 `unwrap()` panic**；release 是 `panic="abort"`，整个编辑器直接退出、未保存数据丢失                                                                                                                                        | `js/binding/fs/internal.rs:311-312, 356, 433-434`                                                               | probe C 复现；**公开 API 也能确定性触发（J1）**：`f.close(); f.readSync(buf)` 一行即崩，不需要竞态，也不需要内部对象（probe p1/p1b） |
| C3  | Critical | **命令行模式光标/视口 panic**：任意尺寸的终端里按 `:` 再按 `←`/`→`/Home/End 必然崩溃（debug 版在 `cursor_ops.rs:275` 断言失败，release 版在 `viewport.rs:231` unwrap 后 abort）；终端尺寸为 0 时按 `:` 再输入任意字符也会崩溃。仓库根目录 9 个 coredump 全部出在这里 | `state/fsm/normal.rs:131`；`state/ops/cursor_ops.rs:273-300`；`ui/viewport.rs:231`                              | probe 3 复现（80x24）；子评审 B 复现（§5.2 U1）                                                                                      |
| C4  | Critical | **`rsvim <目录>` 或打开不可读文件时启动即 panic**                                                                                                                                                                                                                    | `evloop.rs:619`                                                                                                 | 真实二进制两次复现：`rsvim <目录>`、`rsvim /etc/shadow`（不可读文件）都 exit 101                                                     |
| C5  | Critical | **跨行 `<Del>` 后宽度缓存过期 → 越界 panic**（或者静默算错宽度）                                                                                                                                                                                                     | `buf/text.rs:673-684`、`text/cidx.rs:126`                                                                       | 子评审 A 复现（§5.1 B1）                                                                                                             |
| C6  | Critical | **tree-sitter `InputEdit` 在编辑前的旧 rope 上计算**：ASCII/CJK 混合输入时字节增量错误，增量解析树和全量解析不一致，高亮坐标越界                                                                                                                                     | `syntax.rs:1012-1039`                                                                                           | 子评审 A 复现（B2）                                                                                                                  |
| C7  | Critical | **ropey 开了 `unicode_lines`（把 FF/CR/U+2028 当作换行），tree-sitter 只认 `\n`** → 含换页符或孤立 CR 的文件高亮时越界 panic                                                                                                                                         | `syntax.rs:958-973,1136-1143`                                                                                   | 子评审 A 复现（B3）                                                                                                                  |
| C8  | Critical | **文件里有 DEL（0x7F）字符就会 panic**（命中 `unreachable!()`）                                                                                                                                                                                                      | `buf/unicode.rs:65-113`                                                                                         | 子评审 A 复现，我已核实（B4）                                                                                                        |
| H1  | High     | **JSON 模块被拼进模板字符串**：`${...}` 会被**当作代码执行**，含 `\"` 的合法 JSON 会导入失败（这个 bug 继承自 dune）                                                                                                                                                 | `js/module/fs_loader.rs:27-29`                                                                                         | probe F/G                                                                                                                            |
| H2  | High     | **TypedArray 视图的 `byteOffset/byteLength` 被忽略**：`TextDecoder.decode(sub)` 解码整个底层 buffer；`encodeInto(s, sub)` 和 `file.read/write(sub)` 读写底层 buffer 的偏移 0 处，**静默破坏视图外的数据**                                                            | `src/00__web.ts:71,241`；`src/fs.ts:817,840,871,893`                                                            | probe H/I                                                                                                                            |
| H3  | High     | **子进程资源从不释放**（fd/zombie 泄漏）；`wait()` 整个过程持有 Child 的 Mutex；`wait/text` 被标成 `Blocked`，所以**存在长时间运行的子进程时 `:q` 会永久挂起**                                                                                                       | `js/binding/process_async.rs:36,98`；`resource.rs`                                                              | 读代码确认                                                                                                                           |
| H4  | High     | **Runaway JavaScript can freeze the editor.** The execution watchdog was removed. Ctrl-C cannot interrupt a synchronous loop.                                                                                         | [`JsRuntime::enter`](rsvim_core/src/js.rs#L343)                                                                | Deferred. See H4.                                                                                                               |
| H5  | High     | **终端生命周期不健壮**：`run()/init()` 出错时直接 `?` 返回，不恢复终端；没有任何信号处理（SIGTERM/SIGHUP）；panic hook 打印 `payload: Any { .. }`，**panic 消息本身丢失**；coredump 写进当前工作目录                                                           | `rsvim_cli/src/bin/rsvim.rs:65-81`；`evloop/writer/tui.rs:56,68`                                                | 9 个 coredump 都没有 panic 消息                                                                                                      |
| H6  | High     | **npm 包的条件导出无法解析**：oxc 的 `condition_names` 默认为空，`exports: {import: ...}` 的包全部失败，只有 `default` 条件能用                                                                                                                                      | `js/module/fs_loader.rs:62-77`                                                                                         | probe M                                                                                                                              |
| H7  | High     | **退出时 JS 层的事务不被推进**：`Blocked` 只保证正在执行的 Rust 任务完成，loop 退出后 promise continuation 不再执行。`await w(a); await w(b)` 中途退出，文件会被截断                                                                                                 | `evloop.rs:838-841`                                                                                             | 读代码确认 + 调研 §4.9                                                                                                               |
| H8  | High     | **CRLF 文件行首 Backspace 只删 `\n`**，留下孤立的 CR（进而触发 C7）。Windows 默认 `ff=dos`                                                                                                                                                                           | `buf/text.rs:751-775`                                                                                           | 子评审 A 复现，我已核实（B5）                                                                                                        |
| H9  | High     | **`fix_end_of_line` 在 `insert/remove` 内部悄悄改 rope**，undo 历史、语法树和真实文本发生漂移；`from_utf8_lossy` 读入再 `:w` 会**破坏非 UTF-8 文件**                                                                                                                 | `buf/text.rs:600-634`；`buf.rs:405-470`                                                                         | 子评审 A 复现（B6/B9）                                                                                                               |
| H10 | High     | **宽字符、Tab、控制字符在终端上多占列**：canvas 把宽字符的续接格（symbol 为空）也输出成 `" "`，每个 CJK 字符或 emoji 多 1 列，每个 Tab 多 7 列，导致行溢出、光标错位，最后一行溢出时整屏滚动                                                                         | `ui/canvas.rs:236-242`；`ui/viewport/draw.rs:216-229`                                                           | 子评审 B 复现，我已读代码核实（U2）                                                                                                  |
| H11 | High     | **终端 resize 未实现**：三个 FSM 都把 `Event::Resize` 映射成 `None`，canvas 和根布局的尺寸在启动时固定；调大窗口时新区域不绘制，调小时画面换行、滚动、错乱                                                                                                           | `state/fsm/{normal,insert,cmdline_ex}.rs`；`evloop.rs:329-346`                                                  | 读代码确认（U3）                                                                                                                     |
| H12 | High     | **`import.meta` 是空对象（V8 → QuickJS 迁移回归）**：V8 时代提供 `url/filename/dirname/main/resolve`，现在 `Object.keys(import.meta)` 为 `[]`，`import.meta.url` 是 `undefined`。凡是依赖脚本自身路径的配置/插件（以及大量 npm 包）都会拿到 `undefined`              | rsvim 非测试代码里没有任何 import.meta 设置；`rquickjs-core-0.14.0/src/value/module.rs:490-496` 只暴露 `meta()` | 真实二进制 pty 实测：`keys=[] url=undefined main=undefined`；`fs_loader_tests::test_import_meta::resolve_failed1` 失败              |
| H13 | High     | **空行上 `a` / `i` + `→` 后输入，字写进下一行；CRLF 文件的空行里插入会拆开 `\r\n`**：`include_eol` 夹紧越过换行符。release 下**没有任何报错，静默改坏文件**                                                                                                          | `state/ops/cursor_ops.rs:131-134`、`:110-113`                                                                   | probe 实测（U15 / U16，§5.2）                                                                                                        |
| H14 | High     | **异步 `fs.mkdir` 忽略 `mode`**（同步版会设置）：`{mode: 0o700}` 实际得到 755；**d.ts 与实现字段名不一致**（`DirEntry.fileName` vs `name`，`exit` vs `code`）；**`stdin:"piped"` 无法写入也无法关闭**，读 stdin 的子进程永远不退出，`:q` 随之卡死                    | `fs/internal.rs:243-252`；`types/fs.d.ts:40`、`types/process.d.ts:38`；`process.ts`                             | probe 实测（J2 / J3 / J5，§4.6）                                                                                                     |

另外：

- `0634d45` 上 `cargo nextest run --workspace --no-fail-fast` 结果为 **722 个测试，709 通过，13 失败**。13 个失败的原因分四类（详见 §1.2）：C1 相对 import（7）、`import.meta` 为空（2）、测试里仍断言 V8 时代的错误文案（2，**C1 修好之后仍然会失败**）、`encodeInto` 的视图偏移（2）。
- CI 只对 `main` 的 push/PR 触发（`.github/workflows/ci.yml:2-8`），`arch2` 上这些回归都处于盲区；而 `arch2` 把 `rust-version` 提到了 1.95，`main`、`justfile`、`DEVELOPMENT.md`、CI 的 clippy 矩阵都还是 1.90（§6.2），合并时会直接红灯。
- 另外，**公开 API 就能一行触发 C2 的 panic**：`f.close(); f.readSync(buf)`（J1，§3 C2），release 下整个编辑器 abort。
- 本轮新增的中等问题：Ex 命令的 `nargs` / `bang` 属性**只存不检查**（M9）；空命令 `:⏎` 报 "Command `` not found."（M10）；`DEVELOPMENT.md` 新规范与现有代码的差距（§6.6）。

---

## 1. 评审范围与证据

### 1.1 阅读范围

- JS runtime 与绑定：`js.rs`、`js/{ops,timers,resource,ids,err,converter,cmdline,command,module}.rs`、`js/module/{core_loader,fs_loader}.rs`、`js/binding/**`。
- **JS binding 与 TS 层**（子评审，本人抽查）：`js/binding/**`、`src/*.ts`、`types/*.d.ts`，对照 deno / node / llrt / dune 的同类 API
- **事件循环与进程生命周期**（本人）：`evloop.rs`、`evloop/writer/**`、`chan/**`、`cli.rs`、`rsvim_cli/src/bin/rsvim.rs`、`rsvim_cli/build.rs`、`cfg/path_cfg.rs`
- **buf / text / undo / syntax / hl**（子评审，本人抽查）
- **ui / viewport / canvas / state(fsm, ops)**（子评审，本人抽查）
- **rquickjs 用法 vs LLRT**（第一轮子评审，本人抽查）
- **工程**（本人）：`Cargo.toml`、`justfile`、`.github/workflows/*.yml`、`package.json`、`rollup.config.js`、`DEVELOPMENT.md`、RFC 0~6；第二轮还重新跑了 JS bundle（`tsc + rollup + terser`，7 个 `rsvim_core/js/*.min.js` 与已提交版本**逐字节一致**）、`cargo +nightly fmt --check`（干净）、依赖使用情况扫描

### 1.2 可执行证据

| 证据                                                  | 内容                                                                                                                                                  | 结果                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ----------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 完整测试套件（HEAD `0634d45`）                        | `cargo nextest run --workspace --no-fail-fast`                                                                                                        | **722 个测试，709 通过，13 失败**。失败按原因分类：<br>• C1 相对 import（7）：`module_map_tests::test_static_import::{home_dir1,home_dir2,xdg_config_dir1..5}`，全部是 `Error resolving module './util.js' from '…/rsvim.js'`<br>• 错误文案漂移（2）：`home_dir_failed1`（`module_map_tests.rs:840`）、`home_dir_failed2`（`:1099`）断言 `actual.contains("Uncaught Error: Module ")`，现在的文案是 `Uncaught ReferenceError: Error resolving module …`；**C1 修复后仍然失败**，必须改测试（或改 resolver 的文案，见 §4.3）<br>• `import.meta`（2）：`test_import_meta::resolve_failed1`（`:1344`）、`property1`（`:1187`，先被 C1 挡住，C1 修复后会因 `import.meta` 为空继续失败）<br>• H2 `encodeInto`（2）：`text_encoder_tests::test_encode2/3`（`:103`、`:153`） |
| probe 批次 1                                          | 相对 import、JSON、微任务异常、read/close 竞态、exports 条件                                                                                          | C1 / C2 / H1 / H6 复现；"模块加载期 microtask 异常被吞" **未复现**（TS 包装层会 catch），已剔除                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| probe 批次 2                                          | JSON 绝对路径导入、TextDecoder / encodeInto 视图、`clearTimeout(undefined)`、条件导出                                                                 | H1 / H2 / M2 / M3 / H6 复现                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| 真实二进制                                            | `HOME=<tmp> script -qec "rsvim <dir>"`                                                                                                                | C4 复现：`evloop.rs:652` panic，coredump 中同样没有 panic 消息                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| 真实二进制（第二轮）                                  | `rsvim /etc/shadow`（0640 root，不可读）                                                                                                              | C4 再次复现：exit 101，`evloop.rs:652:60`；panic 信息打印在 `?1049l` 恢复序列之后，coredump 写进 CWD（H5）                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| 真实二进制（第二轮）                                  | `XDG_CONFIG_HOME/rsvim/rsvim.js` 里 `setTimeout` 后 `cmd.echo(Object.keys(import.meta) …)`，`script -qec "stty cols 120 rows 24; target/debug/rsvim"` | 屏幕上是 `keys=[] url=undefined main=undefined`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | H12 ✅ |
| probe 批次 3                                          | 80x24 终端（`make_event_loop` + `MockEventReader`）里按 `:` 再按 `←`                                                                                  | C3 复现：`cursor_ops.rs:275` panic，与 coredump 是同一个断言                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| coredump 分析（第一轮；这些文件在本轮复核时已被清理） | 仓库根目录 9 个 `rsvim_coredump_*.log`                                                                                                                | 全部是 `cursor_ops.rs:275`，调用链 `cursor_insert → _update_viewport_after_text_changed → raw_cursor_viewport_move_to`；根因见 C3 / §5.2 U1                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |

probe 源码和输出见附录 A。

---

## 2. 总体评价

### 2.1 arch2 的运行时架构：判断是正确的

```
            ┌──────────── tokio (multi-thread) ───────────┐
 terminal ─▶│ EventStream                                  │
            │ jsrt_rx  ◀── Completion{OpId, Box<dyn Any>} ◀── spawn_op 任务 / spawn_blocking
            │ master_rx◀── ExitReq / SyntaxEditReq          │
            │ Timers::poll_due (BTreeMap<(Instant,seq)>)    │
            └───────────────┬──────────────────────────────┘
                            ▼ (main thread, owns JsRuntime)
                 JsRuntime::enter(f):  f → drain_jobs → flush_rejections → dirty=true
```

- **唯一入口 `JsRuntime::enter`**（`js.rs:343-349`）把"执行 → 清空 job 队列 → 报告未处理 rejection → 标脏"收拢到一处。这正是调研 `js-runtime-event-loop.md` §9 第 4 条"显式定义 checkpoint"的最佳形态。相比之下，LLRT 的 checkpoint 分散在 `idle()`、`async_with` 和 timer 批处理里（调研 §5.5.4）。
- **`OpTable` + `Completion`**（`js/ops.rs`）就是 Deno 的 `PromiseId` 关联模型（调研 §5.4.1），也接近 dune 的 `JsFuture` 完成队列（调研 §5.3.1）。只有 `T: Send` 的纯数据跨线程，`Persistent` 永远留在主线程，从类型上排除了"在别的线程碰引擎"这类 bug。
- **定时器表而不是每个定时器一个 future**（`js/timers.rs`）：`clearTimeout` 是一次 `remove`，闭包立即释放，防抖场景不会累积。`(deadline, seq)` 作 key 保证同一时刻的定时器按创建顺序触发。注释里记录了 `DelayQueue` 同一毫秒槽内逆序弹出的坑，这是很好的工程记录。
- **事件循环**（`evloop.rs:919-1018`，`Rsvim::tick`）：故意**不用** `biased`，靠 tokio 的随机选择保证公平；`SETTLE_MAX_EVENTS=256` 和 `SETTLE_BUDGET=8ms` 防止 JS 事件源饿死输入；`drain_input` 用任务自己的 waker 调 `poll!`，绕开 crossterm `EventStream` 只记住一个 waker 的陷阱（注释写得非常到位）；`render_if_dirty` 只在有变化时重绘。这几点在 node / deno 里都没有现成可抄的，是为编辑器场景专门做对的。
- **QuickJS 自己拥有模块图**（调研 `js-engine.md` §11.3），所以 V8 时代的 `ModuleMap` / `fetch_module_tree` 可以整体删掉。这一点也做对了。

### 2.2 对照调研 §9 的七条"新 runtime 实现启示"

| #   | 启示                                                 | rsvim 现状                                                                                                                                                  | 评价                |
| --- | ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| 1   | 区分 pending promise / ready job / pending native op | promise 归 QuickJS；job 在 `enter` 末尾同步清空；native op 归 `OpTable.pending`；定时器归 `Timers`                                                          | ✅ 清晰             |
| 2   | 定义 completion 归属                                 | resolve/reject 存在 `PendingOp`，按 `OpId` 关联（Deno 式）                                                                                                  | ✅                  |
| 3   | 完成交接期间的 liveness                              | 运行期由 unbounded channel 保证不丢；**退出时 completion 被丢弃，JS continuation 不再执行**                                                                 | ⚠️ 见 H7            |
| 4   | 显式 checkpoint                                      | 每次 `enter` 后 drain；**但** `execute_module` / `install_web_globals` 用 `Promise::finish()` 驱动 job，而它内部走的是会吞异常的 `Ctx::execute_pending_job` | ⚠️ 见 M6            |
| 5   | liveness 与 wake 分离                                | 编辑器的进程寿命由用户 `:q` 决定，不存在"自然结束"，这一条基本不适用；唯一相关的是退出排空                                                                  | ✅（场景不同）      |
| 6   | unref / TLA 策略                                     | 没有 unref；TLA 挂起时 `WouldBlock → Ok(())`。RFC 承诺的"退出时报告 stalled TLA"**没有实现**                                                                | ⚠️ 文档与实现不一致 |
| 7   | 各层的公平性                                         | The event loop checks its budget between events. A running JavaScript callback can still block it.                             | ❌ H4 (deferred)   |

### 2.3 与参照 runtime 的定位对比

| 维度                 | node                           | deno                                                 | dune                     | llrt                                | **rsvim (arch2)**                                                   |
| -------------------- | ------------------------------ | ---------------------------------------------------- | ------------------------ | ----------------------------------- | ------------------------------------------------------------------- |
| 引擎                 | V8                             | V8                                                   | V8                       | QuickJS-ng / rquickjs               | QuickJS-ng / rquickjs 0.14                                          |
| 异步完成模型         | libuv req + 回调               | `PromiseId` + op driver                              | crabuv + `JsFuture` 队列 | rquickjs 内部 scheduler 持有 future | **`OpId` + channel（Deno 式）**                                     |
| 定时器               | libuv timer + JS 链表          | JS 侧 + op                                           | crabuv timer             | `Vec<Timeout>` + 单个驱动 future    | **运行时侧 `BTreeMap` + 单个 `Sleep`**                               |
| microtask checkpoint | callback scope 结束时          | op 完成之后                                          | 每个 tick                | `idle()` 循环                       | **每次 `enter` 结束**                                               |
| ESM 解析             | 自研，条件 `["node","import"]` | `node_resolver`，条件 `deno,node,import,module-sync` | 自研                     | 自研，ESM 用 `import` 条件          | **oxc_resolver，条件为空**（H6）                                    |
| JSON 模块            | 需要 `with {type:'json'}`      | 同左                                                 | 模板字符串拼接（有 bug） | 需要 `type:json`，并转义            | **抄了 dune 的 bug**（H1）                                          |
| CJS                  | 完整                           | 独立 CJS loader                                      | 无                       | 在 ESM 上模拟 require               | 明确不支持                                                          |
| 内部 API 暴露        | `internalBinding` 对用户不可见 | `ext:` 只允许内部模块导入                            | 全局对象                 | 无                                  | **`globalThis.__InternalRsvimGlobalObject` 可被任意脚本调用**（M8） |
| 失控脚本             | 无（服务端可接受）             | 无                                                   | 无                       | 无                                  | **Interruption deferred (H4)**                          |

**结论**：rsvim 的事件循环和 op 模型已经达到 deno / llrt 的水准，而且更贴合编辑器的需求。差距集中在三处：**模块解析的 Node 兼容性**、**Web API 规范符合度**、**编辑器特有的健壮性**（中断、退出、终端恢复）。

### 2.4 值得保留的优点

1. `JsRuntime::enter` 单一入口，以及 `Drop for JsRuntime` 按所有权清理 `Persistent`（`js.rs:510-519`），解决了 QuickJS `JS_FreeRuntime` 断言 abort 的老问题。
2. `OpKind::{Detached, Blocked}` 区分"退出时可丢弃 / 必须等待"，概念是对的（只是粒度不够，见 H7）。
3. `drain_input` 关于 waker 的处理，以及 `event_may_change_state` 过滤鼠标移动事件，都是只在真实终端上才会暴露的细节，处理得很专业。
4. 注释质量高：大量注释解释了**为什么**，而不只是**做了什么**（比如 `timers.rs` 记录的 DelayQueue 逆序问题）。
5. 测试覆盖面广：722 个单测（其中 13 个在 `0634d45` 上是红的），`TestJs::run_until` 把事件循环缩成一个可测的微型版本。

---

## 3. Critical / High 问题详解

### C1 [Critical] 相对 import 全部失败：迁移回归

**位置**：`rsvim_core/src/js/module/fs_loader.rs:126-142`（`FsResolver::resolve_impl`）、`:156-168`（`impl Resolver for FsResolver`）

```rust
let base = Path::new(base).to_path_buf();      // base == "/home/u/.rsvim/rsvim.js"
match resolver.resolve(&base, specifier) {     // oxc 的签名是 resolve(directory, specifier)
```

QuickJS 和 rquickjs 回调 resolver 时，`base` 是**导入方模块的名字**，也就是文件路径。oxc_resolver 的 `Resolver::resolve(directory, specifier)`（`oxc_resolver-11.21.0/src/lib.rs:217-229`）把第一个参数当作**目录**，`require_relative` 直接 `normalize_with(specifier)`，于是得到 `/home/u/.rsvim/rsvim.js/util.js`。

V8 版本在 `2e946a7:rsvim_core/src/js/v8/module.rs:263` 和 `v8/hook.rs:29` 里都先做了 `paths::maybe_parent(&filename)`，**rquickjs 移植时漏掉了这一步**。

**影响**：任何多文件配置或插件都无法加载。裸包名 `import "pkg"` 碰巧还能工作，因为 oxc 会沿父目录逐级查找 `node_modules`。

**证据**：

- `0634d45` 上 `module_map_tests`（现 `js/module/fs_loader_tests.rs`）有 11 个失败，例如 `xdg_config_dir1`：`Error resolving module './util.js' from '/tmp/.tmpY5L938/rsvim/rsvim.js'`
- probe E：`./utils/a.js` 同样失败

**为什么测试没拦住**：`js/module/fs_loader_tests.rs:72-87` 直接调用 `FsResolver::resolve`，传的就是**目录**，绕过了 QuickJS 传入导入方模块名的路径。`FsResolver::resolve` 在 `#[cfg(test)]` 下会重建 resolver，生产环境则复用缓存（`js/module/fs_loader.rs:110-124`）。

**修复**：

```rust
// impl Resolver for FsResolver
let dir = crate::util::paths::maybe_parent(base);   // 现有工具函数
FsResolver::resolve(self, &dir.to_string_lossy(), name)
```

同时删掉 `cfg(test)` 分叉，并补一个"真实 QuickJS 链路 + 嵌套相对导入"的测试（probe E 可以直接转正）。

### C2 [Critical] 异步 fs 与 close 竞态导致后台线程 panic，release 下进程 abort

**位置**：`js/binding/fs/internal.rs:310-312`（`fs_read_s`）、`:432-434`（`fs_write_s`）、`:356`（`fs_read_dir_next_s`）、`:331/375/447`（`unreachable!`）；同类问题还在 `process_async.rs:46,122`

```rust
let res = lock!(resource_table).get(&rid).cloned();
debug_assert!(res.is_some());
match res.unwrap() { ... _ => unreachable!() }
```

`fs.read` 是 `spawn_op(... blocking(move || fs_read_s(table, rid, size)))`（`fs_async.rs:90-115`），真正的查表发生在 blocking 线程上。

**触发**：用户代码 `file.read(buf); file.close();`（忘了 `await`，这很常见）。`close` 在主线程同步执行，先删掉了 rid；blocking 线程随后查不到，就 panic 了。

**证据**（probe C）：

```
thread 'tokio-rt-worker' panicked at rsvim_core/src/js/binding/fs/internal.rs:311:3
C result=Err("fs.read task: task 4 panicked with message \"assertion failed: res.is_some()\"")
```

- debug 下 tokio 把 panic 变成 `JoinError`，promise 被 reject。但 **panic hook 会先执行 `shutdown_raw_mode()`**（`tui.rs:48-52`），于是终端退出 raw 模式和备用屏，而编辑器还在跑，屏幕状态被破坏。
- release（`[profile.release] panic = "abort"`）下**整个进程直接 abort，未保存的 buffer 全部丢失**。

另外，rid 是跨类型的全局计数器（`ResourceId`）。把子进程的 rid 传给 `fs_read` 会命中 `unreachable!()`，而 `__InternalRsvimGlobalObject` 对所有脚本可见（见 M8），任何脚本一行代码就能让编辑器崩溃。`fs_close_s:195` 的 `debug_assert!(handle.is_some())` 同样会在 double close 时 panic，而且 `fs_close_s` 不检查资源类型，传子进程或 decoder 的 rid 也能把它们关掉。

**J1（第二轮新增，Critical）：不需要竞态，公开 API 就能触发同一个 panic。** `src/fs.ts:806-894` 的 `read / readSync / write / writeSync` 都不检查 `#rid`，而 `close()` 会把它置成 `null`（`:754-755`）。`fs.rs:156-186` 里 `rid: Coerced<i32>` 把 `null` 经 `JS_ToInt32` 转成 `0`；`ResourceId` 从 1 开始分配（`resource.rs:8-12`），所以 `0` 一定查不到，于是命中 `internal.rs:311` 的 `debug_assert!(res.is_some())`（release 下是 `:312` 的 `res.unwrap()`）。`Cargo.toml:126` 是 `panic = "abort"`。

```js
const f = fs.openSync(p);
f.close();
f.readSync(new Uint8Array(4)); // 主线程 panic；release 下整个进程 abort
```

probe p1 / p1b 实测：`readSync` → `panicked at rsvim_core/src/js/binding/fs/internal.rs:311:3: assertion failed: res.is_some()`；`writeSync` → `…internal.rs:433:3`。异步版的 `rid` 参数是严格的 `i32`，结果只是抛出一个难懂的 `TypeError: Error converting from js 'null' into type 'i32'`。参照：Deno 的 rid 查表失败返回 `BadResource`；LLRT 统一 `or_throw`。**修复**：TS 侧四个方法先 `assert(!isNil(this.#rid), "fs.File is already closed")`；Rust 侧按上面的思路改成 `ok_or(BadResource)`，rid 参数不要用 `Coerced`。

**修复**：所有 rid 查找改为 `ok_or(TheErr::BadResource(rid))?`，类型不匹配也返回错误；`unsafe { buf.set_len(n) }`（`internal.rs:323-325`）换成 `buf.truncate(n)`。原则上，**JS 可达路径上不允许出现 `unwrap` / `unreachable!` / `debug_assert` 兜底**。另外建议在 `ResourceContainer` 上加"in-flight 计数"，让 `close` 和正在进行的操作串行化，这正是 Deno `ResourceTable` 的 `Rc<dyn Resource>` + `close()` 语义。

### C3 [Critical] 命令行输入框视口过期或为空导致 panic

**位置**：`state/fsm/normal.rs:131`、`state/fsm/cmdline_ex.rs:147,185`、`state/ops/cursor_ops.rs:273-300`、`ui/viewport.rs:231`

cmdline 输入框的视口总是在它隐藏（0x0）的时候计算，进入 `:` 模式时只改布局，不刷新视口。之后的光标移动会复用这个空视口，命中 `debug_assert!(line_idx < viewport.end_line_idx())`。release 下这个断言被编译掉了，崩溃点下移到 `viewport.rs:231`：对空 map 做 `unwrap()`，然后 abort。

**证据**：probe 3（80x24 终端，按 `:` 再按 `←`）输出 `panicked at rsvim_core/src/state/ops/cursor_ops.rs:275:3: assertion failed: line_idx < viewport.end_line_idx()`。仓库根目录的 9 个 coredump 是同一个断言，但走的是 `cursor_insert` 路径，对应"终端尺寸为 0"那条链（子评审 B 在 80x0 / 0x24 / 1x24 下复现）。两条链的详细分析、release 下的行为和修复步骤见 §5.2 U1。这个 bug 横跨两个 evloop 版本，不是 arch2 引入的。

**修复要点**：进入 cmdline 模式后刷新输入框视口；光标代码要能容忍空视口（去掉 `unwrap`，行号按 buffer 夹紧）；启动时校验终端尺寸，并实现 resize（H11）。

### C4 [Critical] 打开目录或不可读文件时启动即 panic

**位置**：`evloop.rs:617-620`

```rust
let (buf_id, buf) = buffer_manager.first_key_value().unwrap();
```

`_init_buffers`（`evloop.rs:559-601`）在 `new_file_buffer` 失败时只记一条消息，不会创建任何 buffer。如果命令行给的**全部**文件都失败（目录、权限不足、`read_file` 出错、`_make_syntax_by_file_ext` 出错），就没有任何 buffer，随后 `_init_windows` 里 `unwrap()` 失败。

**证据**：`HOME=/tmp/... script -qec "rsvim /tmp/rsvim-probe-run/dir"` → exit 101，当时的 coredump 指向 `evloop.rs:652`。

**触发路径**（第二轮核对，不止一条）：只要命令行给的**所有**文件都失败就会 panic，只要有一个成功就有 buffer。会走到 `Err` 的路径有四类：(1) `absolutize` 失败（`buf.rs:265`）；(2) `fs::exists` 出错，例如父目录没有权限（`buf.rs:~278`）；(3) `read_file` 里 `metadata` 或 `read` 失败：目录（EISDIR）、无读权限、非常规文件（B18）；(4) `_make_syntax_by_file_ext(..)?`，即 grammar 加载失败（B13）。其中目录和无读权限最常见。

**修复**：失败时回退到 `new_empty_buffer`（Vim 的行为是打开一个空 buffer，然后显示 `"dir" is a directory`）。

### H1 [High] JSON 模块被拼进模板字符串：代码注入 + 合法 JSON 导入失败

**位置**：`js/module/fs_loader.rs:27-29`

```rust
fn wrap_json(source: &str) -> String {
  format!("export default JSON.parse(`{source}`);")
}
```

这段代码原样来自 dune（`aalykiot/dune/src/loaders.rs:49-51`）。模板字符串会**处理转义**，并且会**执行 `${}` 插值**：

| JSON 内容                             | 结果（probe F/G 实测）                                                         |
| ------------------------------------- | ------------------------------------------------------------------------------ |
| `{"b": "${globalThis.__pwned = 42}"}` | 导入成功，**`__pwned === 42`，JSON 里的表达式被执行了**                        |
| `{"a": "say \"hi\""}`                 | `SyntaxError: Expected ',' or '}' after property value in JSON at position 12` |
| `{"p": "C:\\tmp"}`                    | `\\` 被模板字符串吃掉一层，值被悄悄改错                                        |

JSON 通常被视为"数据"。npm 包里的 `package.json`，或者用户从网上拷来的配色 JSON，都不应该具备执行能力。

**参照**：LLRT `llrt_modules/src/package/loader.rs:91-107` 要求 `with { type: "json" }`，然后用 `escape_json_string` 生成 `JSON.parse("...")`；Node/Deno 同样要求 import attribute。

**修复**：`format!("export default JSON.parse({});", serde_json::to_string(source)?)`，即生成一个经过正确转义的 JS 字符串字面量；或者直接 `export default <source>;`（ES2019 起 JSON 是 JS 的子集，但 `__proto__` 键的语义不同，推荐前者）。同时考虑校验 `attributes` 中的 `type: "json"`（rquickjs 0.14 的 `Loader::load` 已经把 `ImportAttributes` 传进来了）。

### H2 [High] TypedArray 视图的偏移被忽略：静默数据破坏

**位置**：`src/00__web.ts:71`（`encodeInto` 传 `dest.buffer`）、`:241`（`decode` 传 `input.buffer`）；`src/fs.ts:817,840,871,893`（`read/readSync/write/writeSync` 都传 `buf.buffer`）；Rust 侧只接收 `ArrayBuffer`

| 调用                                                          | 期望                          | rsvim（probe 实测）                                                                           |
| ------------------------------------------------------------- | ----------------------------- | --------------------------------------------------------------------------------------------- |
| `new TextDecoder().decode(enc.encode("hello").subarray(1,3))` | `"el"`                        | **`"hello"`**                                                                                 |
| `b=Uint8Array(8).fill('x'); encodeInto("hi", b.subarray(4))`  | `xxxxhixx`                    | **`hixxxxxx`**（写到视图外面去了）                                                            |
| `encodeInto("€", new Uint8Array(2))`                          | `{read:0, written:0}`，不写入 | **`{read:2, written:2}`，写入了半个 UTF-8 序列**                                              |
| `encodeInto("你好，世界！", buf)`                             | `read=6`（UTF-16 码元数）     | `read=18`（`text_encoder.rs:53` 把字节数当成了 read），**现有测试 `test_encode3` 也因此挂掉** |
| `file.read(big.subarray(100,110))`                            | 读最多 10 字节，写入视图      | 按 `big.byteLength` 读，写到偏移 0                                                            |

流式解码、分块读文件、`subarray` 都是极常见的写法，这类 bug 会在用户插件里表现为"偶发乱码 / 数据错位"，很难排查。

**参照**：Deno `ext/web/08_text_encoding.js` 对视图按 `(buffer, byteOffset, byteLength)` 处理；`encodeInto` 由 `op_encoding_encode_into` 返回 UTF-16 的 `read` 计数，且只写入完整的码点。

**修复**：Rust 侧绑定直接接收 `TypedArray<u8>` 或 `(ArrayBuffer, offset, len)`，rquickjs 的 `TypedArray::as_bytes()` 本身就尊重偏移；`encodeInto` 按字符边界截断，`read` 计算 UTF-16 长度。

### H3 [High] 子进程：资源泄漏、持锁 wait、退出挂起

**位置**：`js/binding/process.rs`、`process_async.rs`、`js/resource.rs`

1. **从不移除**：`ChildProcess/Stdout/Stderr` 资源在任何路径上都没有被 `remove`（全仓库只有 `fs_close_s`、`fs_read_dir_close_s` 和 TextDecoder 会调 `remove`）。每 spawn 一次就泄漏一个 `std::process::Child` 和最多 3 个管道 fd。不调用 `wait()` 的子进程会变成 zombie。如果插件每次保存都跑一次 `git status`，长时间使用后就会耗尽 fd。
2. **持锁 wait**：`wait_child` 在 blocking 线程里 `lock!(resource)` 后调用阻塞的 `child.wait()`（`process_async.rs:48-52`），锁一直持有到子进程退出。以后任何需要这把锁的操作（比如将来加上的 `kill()`）都会一起卡住；如果是在主线程同步调用，会**冻结 UI**。
3. **`Blocked` 导致退出挂起**：`wait` 和 `text` 都是 `OpKind::Blocked`（`:36,98`），`close_trackers` 会无限期 `blocked_tracker.wait().await`（`evloop.rs:838-841`）。只要插件启动过一个常驻进程（LSP、watcher、`tail -f`）并在 `await child.wait()`，**用户 `:q` 后编辑器就会停在已经不再绘制的界面上，永久不退出**。这时终端仍处于 raw 模式，而且没有任何提示。
4. **管道死锁**：默认 `stdout: "piped"`。如果脚本先 `await wait()` 再 `text()`，子进程输出超过管道缓冲（约 64KB）就会阻塞在 write 上，`wait` 永远不返回。再叠加第 3 点，`:q` 也会挂住。
5. **`stdin/stdout: "inherit"`** 对 TUI 编辑器是危险选项：子进程直接写终端会破坏画面，直接读 stdin 会抢走 raw 模式下的按键。

**参照**：Deno 的 `Deno.Command.output()` 并发读 stdout/stderr；`ChildProcess` 是一个 resource，`status` 完成后自动 close；Vim/Neovim 退出时会对 job 发信号，有 `E947 Job still running` 确认。

**修复**：

- 改用 `tokio::process::Child`：`wait()` 不占线程、不持锁，可以和 `kill()` 并发。
- `wait` 完成后自动移除 child 资源，stdout/stderr 读到 EOF 后自动移除。
- 退出策略：非 detached 的子进程先 SIGTERM，宽限时间后 SIGKILL。`wait/text` 应改为 `Detached`，或者对 `close_trackers` 加超时和 UI 提示。
- 提供 `output()`（并发收集）和 `kill()`；禁止 `inherit`，或者在文档中注明它会破坏 TUI。

### H4 [High, deferred] Runaway JavaScript can freeze the editor

The optional watchdog (`exec_timeout`, `deadline`, and the QuickJS interrupt handler) has been removed. `JsRuntime::enter` runs JavaScript and drains microtasks on the editor thread. The event loop checks its budget after processing an event, so a synchronous loop in `:js` or a timer callback can block both input and redraws. In raw mode, Ctrl-C reaches the editor as a key event, which the blocked event loop cannot process. [JavaScript entry point](rsvim_core/src/js.rs#L343) · [Event loop budget](rsvim_core/src/evloop.rs#L219)

**Deferred.** Revisit user-triggered interruption in a future change. One option is to capture Ctrl-C independently of the editor loop and pass a cancellation flag to a QuickJS interrupt handler.

### H5 [High] 终端与进程生命周期

| 问题                                                                                   | 位置                                                         | 后果                                                                                                                                                                                              |
| -------------------------------------------------------------------------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `init()?` / `run().await?` 出错直接返回，不执行 `shutdown()`                     | `rsvim_cli/src/bin/rsvim.rs:73-79`                           | 渲染时 stdout 写失败（终端断开、EIO 等）后，**终端停在 raw 模式和备用屏**                                                                                                                         |
| 没有任何信号处理（tokio 的 `signal` feature 开了却没有用到）                           | 全仓库 `rg "signal::"` 没有结果                              | SIGTERM/SIGHUP 按默认行为直接终止进程：不恢复终端、不保存、没有 swap                                                                                                                              |
| panic hook 用 `{panic_hook_info:?}` 打印                                               | `tui.rs:56,71`                                               | 输出 `payload: Any { .. }`，**panic 消息丢失**。9 个 coredump 加上我复现的那个都看不到断言内容                                                                                                    |
| coredump 写到 `Path::new(log_name)`，也就是 CWD                                        | `tui.rs:68`                                                  | 用户在项目目录里崩溃一次就留下一个文件（第一轮评审时本仓库根目录就有 9 个，本轮复核时已被清理；本轮用 `rsvim /etc/shadow` 重新复现，文件确实落在 CWD，且在终端恢复序列**之后**才打印 panic 信息） |
| 后台任务 panic 也会触发 hook 里的 `shutdown_raw_mode()`                                | `tui.rs:48`                                                  | unwind 配置（dev/nightly）下 tokio 会吞掉任务 panic、编辑器继续运行，**但终端已经被切出 raw 模式**                                                                                                |
| `std::process::exit` 在 `block_on` 里调用                                              | `rsvim_cli/src/bin/rsvim.rs:81`                                                | 跳过析构（规避了 QuickJS 断言，可以接受），但 logger 可能来不及 flush                                                                                                                             |
| `shutdown_raw_mode` 不发送 `cursor::Show`，也不发送 `SetCursorStyle::DefaultUserShape` | `tui.rs:29-43`；`editor_writer.rs:50` 在每帧绘制时先隐藏光标 | 绘制中途 panic、或者在插入模式（竖线光标）下退出后，shell 的光标会**保持隐藏或保持编辑器设置的形状**                                                                                              |

**修复**：

- 用 RAII `TerminalGuard`（`Drop` 里恢复终端）包住整个 `block_on`。
- 用 `tokio::signal::unix` 处理 SIGTERM/SIGHUP/SIGCONT：恢复终端，尽力写出 swap 或备份，然后退出。
- panic hook 改用 `{panic_hook_info}`（Display 会打印消息和位置），或者手动 `downcast_ref::<&str>/String`。
- coredump 写到 `PATH_CONFIG.cache_home()`（或 `$XDG_STATE_HOME/rsvim`），并在 stderr 打印路径。
- hook 里判断 `std::thread::current().name()`，只在主线程 panic 时恢复终端，或者在 release 之外也用 abort。

### H6 [High] npm 条件导出无法解析

**位置**：`js/module/fs_loader.rs:62-77`（`create_resolve_opts`）

oxc_resolver 的默认值是 `condition_names: vec![]`、`main_fields: ["main"]`（`oxc_resolver-11.21.0/src/options.rs:546,554`）。

**证据**（probe M）：`exports: {".": {"default": "./esm.js"}}` 可以解析；`exports: {".": {"import": "./esm.js", "require": "./cjs.cjs"}}` 报 `Error resolving module 'pkg'`。现代双格式 npm 包绝大多数用的是后一种写法。这直接和 RFC 0 / RFC 3 "用 npm 管理插件"的目标冲突。

**参照**：Node ESM resolver 用 `["node", "import"]`；Deno 用 `["deno", "node", "import", "module-sync"]`（`deno/libs/node_resolver/resolution.rs:80-95`）；LLRT 在 ESM 场景用 `import`（`llrt_modules/src/package/resolver.rs:745`）。

**修复**：`condition_names: ["rsvim", "import", "module", "default"]`，`main_fields: ["module", "main"]`，`extensions: [".js", ".mjs", ".json"]`；删掉没有作用的 `extension_alias: [(".js", [".js"])]`。解析失败时用 `Error::new_resolving_message(base, name, oxc_err.to_string())`（rquickjs 0.14 提供，`result.rs:160`），把 oxc 的具体原因（比如 `PackagePathNotExported`）透出给用户，而不是一个笼统的 `ReferenceError`。

### H7 [High] 退出时只等 Rust 任务，不推进 JS 事务

**位置**：`evloop.rs:838-842`（`close_trackers`）；RFC `2-EventLoop.md` 的 Exiting 一节

`Blocked` 保证的是"已经在跑的那个 tokio 任务跑完"，但 completion 通过 channel 送回来的时候，loop 已经退出，**promise 永远不会 settle，后续的 `await` 永远不会执行**：

```js
const f = await fs.open(path, { write: true, truncate: true });
await f.write(header); // 正在执行时用户按下 :q
await f.write(body); // ← 永远不会开始，文件被截断成只有 header
f.close();
```

这就是调研 `js-runtime-event-loop.md` §4.9"从 native 操作到 JS job 的 keep-alive 交接"讨论的问题：一个结果已经就绪但还没交给 JS 的 op，必须被某个 registry 或控制流不变量覆盖。Deno 的做法是只要还有 refed op 就继续转 loop（调研 §5.4.5）。

**修复建议（编辑器版本的 liveness 策略）**：收到退出请求后进入一个"排空模式"，不再接收终端输入，只处理 `jsrt_rx` 和定时器，直到 `pending` 中不再有 `Blocked` 类 op、也没有新的 completion 为止，并设置上限时间（例如 3s），超时后在 stderr 列出被放弃的 op。这样 `Blocked` 的语义才从"Rust 任务"升级成"用户事务"。

### H12 [High] `import.meta` 是空对象：V8 → QuickJS 迁移回归（第二轮新增）

**位置**：`rsvim_core/src/js/module/fs_loader.rs:193-204`（`impl Loader for FsLoader`，`Module::declare` 之后什么都没做）；`rquickjs-core-0.14.0/src/value/module.rs:490-496`（`Module::meta()` 只是 `JS_GetImportMeta`，QuickJS 创建的是一个**空的、无原型**的对象，`quickjs.c:31740`）

V8 时代由 `host_initialize_import_meta_object_cb`（`rsvim_core/src/js/v8/hook.rs:45-99`，在 `faea828 "refactor(js): run javascript through a host-owned event loop"` 里随 V8 一起删除）给每个模块填充 `url`、`filename`、`dirname`、`main`、`resolve`。迁移之后 `rsvim_core` 的非测试代码里没有任何一处设置 `import.meta`（`rg "import_meta|\.meta\(\)"` 只命中测试）。

**实测**（真实二进制，pty，`rsvim.js` 里 `setTimeout` 后 `cmd.echo`）：

```
keys=[] url=undefined main=undefined
```

**影响**：

- 配置脚本和插件无法知道自己所在的路径，`new URL("./data.json", import.meta.url)`、`import.meta.dirname` 这类模式全部失效（且是**静默**的，`undefined` 而不是报错，最难排查）。
- 现有测试 `fs_loader_tests::test_import_meta::resolve_failed1`（`:2498`）失败；`property1`（`:2266-2341`）目前先被 C1 挡住，**C1 修好后会因为 `import.meta` 为空继续失败**。所以修 C1 之后测试仍是红的，需要同时修这里。
- `import.meta` 没有出现在 `types/*.d.ts` 里，TS 用户拿不到类型提示，也看不到它曾经是公开 API；但 CHANGELOG 里有 "Test empty arguments for import.meta.resolve (#666)"，说明它是被当作功能维护过的。

**参照**：

| runtime               | 做法                                                                                                         | 位置                                                                |
| --------------------- | ------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------- |
| LLRT（同为 rquickjs） | 在 `Loader::load` 里 `Module::declare` 之后 `module.meta()?.prop("url", "file://" + path)`，**只提供 `url`** | `llrt/llrt_modules/src/package/loader.rs:158-164`                   |
| dune（V8）            | `host_initialize_import_meta_object_cb` 设置 `url/filename/dirname/main/resolve`，`resolve` 是带 data 的函数 | `dune/src/hooks.rs:49-106`（`import_meta_resolve` 在 `:87`）        |
| deno                  | 在 module map 里按模块填充 `url/main/filename/dirname/resolve`                                               | `deno/libs/core/runtime/{setup,bindings,jsruntime}.rs`              |
| 调研                  | "embedder 通过 `JS_GetImportMeta` 填充 meta"                                                                 | `js-engine.md:716,819`，`js-runtime-modules.md` 的 import.meta 一节 |

**修复建议**：

1. 在 `impl Loader for FsLoader`（以及 `:js` 用的合成模块）里，`Module::declare` 之后立刻 `let meta: Object = module.meta()?;` 并设置 `url`（`file://` + 绝对路径，注意 Windows 路径和百分号转义）、`filename`、`dirname`。
2. `main`：`JsRuntime` 记录入口模块名（`execute_module` 的第一个参数），loader 里比较 `name == entry`。
3. `resolve(specifier)`：用 `Function::new` 创建闭包，捕获该模块的 `name` 和共享的 `Arc<OxcResolver>`，返回 `file://` URL 字符串，找不到时抛 `TypeError: Module \`…\` not found`（与现有测试 `resolve_failed1` 的预期一致）。
4. 在 `types/` 里补上 `ImportMeta` 的声明，并让 `property1` 之外再加一个不依赖相对 import 的最小测试，防止以后再被别的回归遮住。

---

## 4. JS 运行时专项（对照三篇调研）

### 4.1 引擎嵌入：rquickjs 用法（对照 `js-engine.md` 与 LLRT）

> 本节以子评审 C 的报告为基础，我对关键说法做了抽查（rquickjs 的 panic 延迟重抛、`String::to_string` 的 `from_utf8` 都核对了源码）。和第 3 节重复的条目（TypedArray 视图 = H2、script interruption = H4、`finish()` 吞异常 = M6、定时器偏差 = §4.4、内部对象暴露 = M8）这里不再展开。

**总体判断**：rsvim 对 rquickjs 的用法**整体正确且克制**。不用 `futures`/`parallel` 特性，不用 rquickjs 自带的 scheduler，所以 JS 值不会被 Rust future 捕获，`Persistent` 只存在于 Rust 侧的表里，不会出现 GC 看不见的跨 Rust 环。没有 `#[rquickjs::class]`，也就不需要 `Trace`。5 处 `unsafe` 全部是 sound 的。问题集中在**防御性**上。

**补充到 C2：panic 在 binding 回调里的表现（第二轮修正）。** rquickjs 0.14 在回调里 `catch_unwind` 捕获 panic 并存进 opaque，然后向 JS 抛出一个**可以被 catch 的异常**；是否以及何时 `resume_unwind` 取决于异常回到 Rust 的路径（`rquickjs-core-0.14.0/src/result.rs:690-730`）。第一轮用独立程序复现过"被 JS 吞掉、在毫不相关的 `ctx.eval("throw 1")` 里才 panic"的延迟引爆；第二轮在真实的 `execute_module` 路径上实测（probe p1）则是 panic 被转成 `Uncaught Exception generated by QuickJS`，测试照常结束，没有再次 panic。所以更准确的说法是：**debug 下表现为一条毫无信息量的 Uncaught Exception（也可能在之后某次不相关的调用里延迟重抛），release（`panic=abort`）下是立即 abort**。两种情况都说明 binding 里绝对不能有 `unwrap`。LLRT 的做法是所有 binding 用 `or_throw*` 返回错误（`llrt/libs/llrt_utils/src/result.rs:37-62`）。

| #   | 严重度  | 问题                                                                                                                                                                                                                                                                                                                                                                                                                     | rsvim 位置                                          | 参照 / 建议                                                                                                                                                                        |
| --- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| E1  | Medium  | **lone surrogate 导致所有 `String` 参数失败**：QuickJS 内部把孤立代理项编码成非法 UTF-8，rquickjs 的 `String::to_string` 对结果做 `str::from_utf8`（`value/string.rs:23`）。于是 `new TextEncoder().encode("\uD800")` 抛 TypeError（规范要求输出 `EF BF BD`），`cmd.echo`、路径参数等所有 `String/Coerced<String>` 形参都有这个问题                                                                                      | `text_encoder.rs:30-36` 等                          | LLRT `get_lossy_string`（`llrt_utils/src/bytes.rs:20-37`）                                                                                                                         |
| E2  | Medium  | **没有内存上限**：没有调用 `set_memory_limit`。`arr.push(new Array(1e6))` 这种失控分配会一直涨到 OOM killer 杀掉编辑器。rsvim 没开 `rust-alloc`，所以这个限制**是有效的**（开了 `rust-alloc` 就会变成 no-op，`runtime/base.rs:150-160`）                                                                                                                                                                                 | `js.rs:252-253`                                   | 建议 512MB~1GB；**不要**抄 LLRT 的 `rust-alloc`                                                                                                                                    |
| E3  | Low~Med | **`Persistent` 与 runtime 的销毁顺序靠手工维护的清单**：`Drop for JsRuntime` 手动清理三张表。`CommandFuture` 是 `Clone` 的，里面持有带 `Persistent` 的 `Rc<CommandDefinition>`，只要有一个 clone 活得比运行时久，`JS_FreeRuntime` 就会断言 abort（rquickjs-sys 默认开启断言）。现在的代码是正确的，风险在于"下一个存 `Persistent` 的地方"                                                                                   | `js.rs:505-518`；`js/command.rs:35-45`           | rquickjs 会在 `JS_FreeRuntime` 之前清空 userdata（`runtime/raw.rs:133-143`）：把所有持有 JS 值的表**只放在 userdata 里**，顺序就自动正确了。命令回调不要放进 `Arc` 共享的 `Editor` |
| E4  | Low     | **异步 op 的错误没有 JS 栈**：rejection 的 Error 是在 `complete()` 里构造的，此时 JS 栈为空，所以只显示 `Uncaught (in promise) Error: …`，没有 `file:line`                                                                                                                                                                                                                                                               | `js.rs:408-419`；`ops.rs:94-101`                  | LLRT 在 spawn 时捕获调用栈并附加到错误上（`llrt_context/src/lib.rs:34-38,68-85`）                                                                                                  |
| E5  | Low     | **遗留的 pending exception**：`obj.get("grammarPath").ok()`、`obj.get("bang").unwrap_or(false)` 丢弃了 `Error::Exception` 却没有 `ctx.catch()`，getter 抛出的异常会残留在上下文里，被后续的 `capture_exception` 误报。类型不匹配会被静默替换成默认值（`{force: 0}` 变成 `true`）。`flush_rejections` / `report_error` 会在 `enter` 之外执行用户的 getter/`toString`（抛出异常也没人 catch）               | `syn.rs:106-108`；`cmd.rs:66,82`；`js.rs:479-494` | —                                                                                                                                                                                  |
| E6  | Low     | **TextDecoder 细节**：`encoding` 返回原始 label（`"UTF8"` 不会规范化成 `"utf-8"`）；`fatal/ignoreBOM` 要求必须是真正的 boolean（规范是 ToBoolean）；流式解码状态放在全编辑器共享的 resource table 里，GC 回收 decoder 时泄漏；UTF-16 → `String` → JS 字符串做了两次转码                                                                                                                                                  | `00__web.ts:189-195`；`text_encoder.rs:93-191`      | LLRT 用 `#[rquickjs::class] #[derive(Trace, JsLifetime)] TextDecoder` 把状态放在对象里（`llrt_util/src/text_decoder.rs:8-19`，需要开 `macro` feature）                             |
| E7  | Low     | GC 阈值和栈大小用的是 QuickJS 默认值（256KB / 1MB）。LLRT 用 20MB / 512KB。打字时频繁的小 GC 可以考虑调到 4~16MB（**先测量**）                                                                                                                                                                                                                                                                                           | `js.rs:252`                                       | `llrt_core/src/vm.rs:60-69,115-116`                                                                                                                                                |
| E8  | Low     | `Rejections::forget` 每次都要 clone、restore、比较全部条目，"先 reject 后 catch"的突发是 O(n²)                                                                                                                                                                                                                                                                                                                           | `js.rs:209-217`                                     | 以对象指针作为身份（LLRT 用 `JS_VALUE_GET_PTR`）                                                                                                                                   |
| E9  | Low     | **版本风险**：依赖写的是 `"0.14"`（caret）。rsvim 依赖 rquickjs 的三处实现细节：`Ctx::execute_pending_job` 吞异常、`finish()` 返回 `WouldBlock`、QuickJS-ng 对延迟处理的 rejection 上报两次（先 handled=false，再 handled=true）。patch 版本都可能改变这些行为。`js.rs:95` 文档示例写的版本 `2024-01-13` 也已过时（实际是 QuickJS-ng `0.16.2`）。commit 227aae9 "fix quickjs version" 只修了版本的**展示**，没有锁定版本 | `Cargo.toml:99-104`                                | 锁定 `=0.14.0`，并为这三处行为各写一个显式测试（`js_tests.rs` 已经覆盖了一部分）。LLRT 用的是 rquickjs 0.12，**只能抄模式，不能直接复用 crate**                                  |
| E10 | FYI     | `00__web.ts:7` 自称 WinterTC 兼容，但缺少 `console`（`Context::full` 不提供 `console`，`console.log` 会直接 ReferenceError，从别处搬来的插件代码大多会因此挂掉）、`structuredClone`、`atob/btoa`、`URL`、`AbortController`、`EventTarget`、`crypto.getRandomValues`                                                                                                                                                      | —                                                   | LLRT 提供 `console` 和 `structuredClone`（`vm.rs:210-213`）                                                                                                                        |

**启动成本实测**（子评审在 release 构建、WSL2 上用独立程序测量）：`Runtime::new + Context::full` 约 0.2ms；启动时只编译 `00__web.min.js`（4KB）约 0.12ms，其余 6 个 core module 由 `CoreLoader` 按需加载；7 个模块全部编译约 0.61ms，换成字节码加载约 0.09ms（字节码体积是源码的 2.9 倍）。**最多省 0.5ms**，代价是二进制变大、字节码绑定特定的 QuickJS-ng 构建、`Module::load` 是 `unsafe`。因此**不建议**照搬 LLRT 的字节码预编译。LLRT 需要它是因为内嵌了数 MB 的 AWS SDK。

**从 LLRT 抄什么、不抄什么**

| LLRT 做法                                                                                               | 是否照搬                      | 理由                                                                                                     |
| ------------------------------------------------------------------------------------------------------- | ----------------------------- | -------------------------------------------------------------------------------------------------------- |
| `ObjectBytes` / `TypedArray::as_raw` 处理字节缓冲（`llrt_utils/bytes.rs:448-519`）                      | ✅ 抄                         | 修 H2                                                                                                    |
| `encode_into` 的字符边界和 UTF-16 `read`；`get_lossy_string`                                            | ✅ 抄                         | 修 H2 / E1                                                                                               |
| `#[rquickjs::class] + #[derive(Trace, JsLifetime)]` 管理持有 native 状态的对象（TextDecoder、文件句柄） | ✅ 抄（需要 `macro` feature） | GC 自动释放，不再需要全局 id 表，也就不会有 id 混用（C2）                                                |
| `or_throw*`，binding 永不 unwrap                                                                        | ✅ 抄                         | 修 C2                                                                                                    |
| 发起异步 op 时捕获调用栈                                                                                | ✅ 抄                         | E4                                                                                                       |
| 宽容的 `clearTimeout(Opt<Value>)` 和 `Opt<f64>` delay（`llrt_timers/lib.rs:167-181,241-252`）           | ✅ 抄                         | §4.4                                                                                                     |
| 显式设置 `set_max_stack_size` / `set_gc_threshold`                                                      | ✅ 抄（数值自己调）           | E7                                                                                                       |
| `console`、`structuredClone`                                                                            | ✅ 抄行为（不抄 crate）       | E10                                                                                                      |
| 字节码预编译                                                                                            | ❌                            | 收益 ≤0.5ms，还有升级风险                                                                                |
| `futures` + `parallel`、`AsyncRuntime` / `ctx.spawn`                                                    | ❌                            | rsvim 的运行时自有完成队列更简单；`parallel` 会引入锁，以及 LLRT 里对原始上下文指针的 `unsafe impl Send` |
| `rust-alloc`                                                                                            | ❌                            | 会让 `set_memory_limit` 失效                                                                             |
| 不安装 rejection tracker（静默丢弃）                                                                    | ❌                            | rsvim 的"先记录、drain 后再 flush"做法更好                                                               |
| 不安装 interrupt handler、不设内存上限                                                                  | ❌                            | Script interruption is deferred (H4). See E2 for the memory limit.                        |
| 以原始 runtime 指针为键的全局 `RT_TIMER_STATE`                                                          | ❌                            | rsvim 每个 `JsRuntime` 一张 `Timers` 表、按 `(deadline, seq)` 排序，更干净                                      |

### 4.2 调度与 checkpoint（对照 `js-runtime-event-loop.md`）

**M6 [Medium] `Promise::finish()` 绕过了自己设计的 checkpoint。** `JsRuntime::execute_module`（`js.rs:376`）、`install_web_globals`（`binding.rs:113`）都用 `promise.finish()` 驱动 job。rquickjs 0.14 的 `finish` 内部循环调用 `Ctx::execute_pending_job()`（`rquickjs-core-0.14.0/src/value/promise.rs:137-147`），**job 抛出的异常会被直接 `ctx.catch()` 丢弃**（`context/ctx.rs:399-414`）。`js.rs:461-463` 的注释说"drain 用 `Runtime::execute_pending_job` 是为了不吞异常"，但模块求值这条主路径恰恰绕过了它。

实测影响有限：TS 层的 `queueMicrotask` 包装会 catch 后调用 `reportError`（probe B 中两条消息都报出来了），所以普通用户代码一般看不到这个问题。但 interrupt（超时）这类**不可 catch 的异常**和 OOM，在模块加载阶段会被静默吞掉。

建议在 `enter` 内只做 `Module::evaluate`，把模块 promise 存成 `Persistent`，由 `enter` 自己的 `drain_jobs` 推进，结束后再检查 `promise.state()`。这样所有路径都走同一个 checkpoint。

**M7 [Medium] TLA 语义的注释与实现。** `js.rs:357-361`、`:378-379` 说 "a promise that will never settle"，这不准确。`await fs.readFile()` 这样的 TLA 会在 op 完成后继续执行，只是**发生在 UI 初始化之后**：`_init_config` 先于 `_init_buffers/_init_windows`（`evloop.rs:503-513`）。于是 `rsvim.js` 里 `await` 之后的 `opt.set(...)` 是在首个窗口创建之后才生效的，这和 Vim"配置先于首个窗口完全生效"的语义不同。RFC 2 承诺的"退出时报告 stalled TLA"也没有实现。建议：

- 文档写明配置文件里 TLA 的生效时机。或者在 `_init_config` 之后先运行一个有上限的"排空"阶段再初始化窗口，类似 Deno 对主模块求值的等待。
- 退出时对仍处于 pending 的入口模块 promise 打一行诊断。

**事件源公平性**：`pop_ready` 每轮固定按 master → jsrt → timer 的顺序取（`evloop.rs:243-251`）。在 256 事件 / 8ms 的预算内，持续不断的 master 消息（比如语法解析请求）会排在 timer 前面。目前没有实际影响，记一笔 FYI。

**`enter` 总是 `dirty = true`**（`js.rs:347`）：一个什么都不做的 `setInterval(f, 16)` 也会每秒触发 60 次整棵 widget 树的 draw 加 diff。可以考虑让修改编辑器状态的 binding（`buf`、`opt`、`cmd.echo` 等）显式标脏，纯 JS 计算不触发重绘。[Low/Perf]

### 4.3 模块系统（对照 `js-runtime-modules.md`）

调研 §2.2 / §13 的结论是"QuickJS 自己拥有模块图，host 只需要写 resolver 和 loader"。rsvim 做到了这一点（`js/module/core_loader.rs`、`js/module/fs_loader.rs`、`js.rs:260-269` 的 tuple loader），把 V8 时代整套 `ModuleMap` 删掉是正确的取舍。剩下的问题都在 resolver/loader 本身：

| 问题                                        | 严重度   | 位置                           | 说明                                                                                                                                                                                                                                                                   |
| ------------------------------------------- | -------- | ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 相对路径 base 当成目录                      | Critical | `js/module/fs_loader.rs:132`             | C1                                                                                                                                                                                                                                                                     |
| JSON 模板字符串注入                         | High     | `js/module/fs_loader.rs:27`              | H1                                                                                                                                                                                                                                                                     |
| `condition_names` 为空                      | High     | `js/module/fs_loader.rs:62`              | H6                                                                                                                                                                                                                                                                     |
| resolver 错误信息被丢掉                     | Medium   | `js/module/fs_loader.rs:164-166`             | `new_resolving(base, name)` 丢掉了 oxc 的原因，用户只看到 `ReferenceError: Error resolving module`，应该用 `new_resolving_message`                                                                                                                                     |
| resolver 与 loader 各建一份 oxc 缓存 | Low | `js.rs:260-269` | 已在 `d27f232` 拆成 `FsResolver` 和 `FsLoader`，只有前者持有 `OxcResolver`。 |
| `cfg(test)` 下 resolve 走另一套实现         | Medium   | `js/module/fs_loader.rs:110-124`         | 目录参数的直接测试无法覆盖 C1，生产 resolver 还会复用缓存                                                                                                                                                                                                                             |
| 模块源码同步读盘                            | Low      | `js/module/fs_loader.rs:31-47`           | 调研 §1 第 6 条：Node 主线程、txiki、LLRT 都同步加载本地模块，可以接受；但运行期的动态 `import()` 在网络文件系统上会阻塞 UI，需要在文档里写明                                                                                                                          |
| `:js` 每次执行都创建新模块 `<command-js:N>` | Low      | `js/command.rs:70-76`         | QuickJS 不卸载模块，长会话中内存单调增长；而且 base 名不是路径，`:js import("./x.js")` 会相对一个不存在的目录解析。可以考虑对 `:js` 用 `ctx.eval`（脚本语义），或者给它一个以 CWD 为基准的合成路径                                                                     |
| CJS 不支持                                  | FYI      | `js/module/fs_loader.rs:80-90`         | 明确的取舍，但 RFC 3 / 3.2 还在描述 npm + babel runtime 的 CJS 场景。建议在 RFC 里写清楚"ESM-only"，或者按调研 §11.3 的建议选定一个明确的兼容目标（LLRT 式模拟有已知的语义差异）                                                                                       |
| 未编译的 import map | Low | 原 `js/import_map.rs` | 已在 `4071ab7` 删除。 |
| `import.meta` 没有设置                      | High     | `js/module/fs_loader.rs:193-204`         | **H12**                                                                                                                                                                                                                                                                |
| 测试里仍断言 V8 时代的错误文案              | Medium   | `js/module/fs_loader_tests.rs:1994,2253` | `home_dir_failed1/2` 期望 `Uncaught Error: Module `，现在是 `Uncaught ReferenceError: Error resolving module …`。这两个测试在 C1 修好后**依然失败**，要么改测试，要么顺手把 resolver 的文案改成带原因的 `new_resolving_message`（见本表"resolver 错误信息被丢掉"一行） |
| 自定义 `ModuleLoader` trait | Low | `js/module.rs:11-17` | 已在 `d27f232` 删除，文件系统加载走 rquickjs 的 `Resolver` 和 `Loader`。 |

**M8 [Medium] 内部 API 暴露在全局。** `globalThis.__InternalRsvimGlobalObject`（`binding.rs:51,77`）对所有用户脚本可见，可以绕过 TS 层的全部参数校验直接调用（C2 的 `unreachable!` 就能借此一行触发）。插件作者也会开始依赖这些内部名字，以后就没法改了。参照调研 §12 中 Deno 的 `ext:` 限制（`deno/libs/core/modules/map.rs:1520-1549`，只允许内部模块导入 `ext:` 说明符）：

- 把 internal object 改成只有 `rsvim:*` 内部模块能导入的 `rsvim:internal`（在 `CoreResolver::resolve` 里检查 `base.starts_with("rsvim:")`）。
- 或者 bootstrap 结束后执行 `delete globalThis.__InternalRsvimGlobalObject`，各内部模块在顶层先把它捕获到模块作用域里。

### 4.4 Web API 规范符合度

| API                                 | 问题                                                                         | 严重度 | 证据                           | 参照                                                                                                                       |
| ----------------------------------- | ---------------------------------------------------------------------------- | ------ | ------------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| `TextDecoder.decode(view)`          | 忽略 byteOffset/byteLength                                                   | High   | probe H                        | Deno `08_text_encoding.js`                                                                                                 |
| `TextEncoder.encodeInto`            | 忽略视图偏移；会写入半个码点；`read` 返回的是字节数                          | High   | probe I/J，`test_encode3` 失败 | 同上                                                                                                                       |
| `clearTimeout(undefined/null)`      | **抛出断言错误**（`00__web.ts:453`）                                         | Medium | probe K                        | Node `lib/timers.js:144-156` 静默忽略；Deno `02_timers.js:115` 用 `id = 0` 默认值。`clearTimeout(this.timer)` 是极常见写法 |
| `setTimeout` 回调抛异常             | `activeTimers.delete(id)` 放在 `callback()` 之后，抛异常时条目和闭包永久泄漏 | Medium | `00__web.ts:487-488`           | 改成 `try/finally`，或者先删再调                                                                                           |
| JS 侧 id 与 Rust `TimerId` 双重映射 | 两套计数器加一个 Map，没有带来任何收益                                       | Low    | `00__web.ts:388-389`           | Rust 的 `TimerId` 本身就是从 1 开始的 i32，直接返回即可                                                                    |
| delay > 2³¹-1                       | clamp 到最大值                                                               | Low    | `00__web.ts:378`               | Node/浏览器的做法是改成 1ms 并给出 `TimeoutOverflowWarning`                                                                |
| `queueMicrotask` 的注释             | "v8 doesn't provide any mechanism…"，V8 已经不用了                           | Low    | `00__web.ts:514`               | —                                                                                                                          |
| 缺失的常用全局                      | `console`、`structuredClone`、`AbortController`、`URL`、`performance.now()`  | FYI    | —                              | 插件生态普遍默认存在这些全局；LLRT 和 txiki 都提供了                                                                       |

### 4.5 fs / process API 设计（对照 Deno / Node）

- **错误只有字符串**：`spawn_op` 把错误 `to_string()` 后用 `Exception::throw_message` 抛出（`ops.rs:100,233`）。插件无法区分 `NotFound` 和 `PermissionDenied`，只能匹配消息文本。Deno 有 `Deno.errors.NotFound` 等错误类，Node 有 `err.code === 'ENOENT'`。建议至少附带 `code` 字段。[Medium]
- **`fs_write` 用的是 `write` 而不是 `write_all`**（`internal.rs:438`）：短写的字节数会返回给 JS，需要确认 TS 层的 `writeAll` 有循环。[Low]
- **blocking 池无上限**：在 JS 循环里发起 1 万个 `fs.readFile`，会拉起到 tokio 默认的 512 个 blocking 线程。rust-async-patterns 的建议是"don't spawn unboundedly"，可以加一个 `Semaphore`。[Low]
- **`ops.rs` 文档声称可以 abort**（"can be counted, dropped and (for the tokio side) aborted"，`ops.rs:17`），但 `PendingOp` 里没有保存 `AbortHandle`，实际上无法 abort。要么补上 `AbortSignal` 支持，要么改掉文档。[Low]

### 4.6 binding / TS 层第二轮发现（J1–J10）

> 由 binding / TS 子评审给出，并附有可运行的 probe（`/tmp/rsvim-review2-probes/zz_review2_probe_tests.rs`，p1、p1b、p2、p3 四组，在临时 worktree 中运行，主仓库没有改动）。J1 已并入 C2（§3）。表中"参照"列的 Deno / Node 路径都已核对。

| #   | 严重度           | 问题                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | 位置                                                                                               | 证据与参照                                                                                                                                                                                                                                                                                                                            | 修复                                                               |
| --- | ---------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| J2  | High（安全相关） | **异步 `fs.mkdir` 忽略 `mode`**，目录权限比预期宽：`fs_mkdir_a` 只调用了 `DirBuilder::new().recursive(..).create(path)`，没有设置 mode；同步版 `fs_mkdir_s:233` 会 `builder.mode(options.mode)`                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `fs/internal.rs:243-252`（对照 `:233`）                                                            | probe p2：同样传 `{mode: 0o700}`，异步版得到 **755**，同步版得到 **700**。Deno `ext/fs/std_fs.rs:137-143` 的 async 版在 `spawn_blocking` 里复用同一个 `mkdir(&path, recursive, mode)`                                                                                                                                                 | unix 下补 `.mode()`，或直接复用 sync 实现                          |
| J3  | High             | **d.ts 与实现字段名不一致**，按类型写的代码拿到 `undefined`：(a) `DirEntry` 声明 `fileName`（`types/fs.d.ts:40`、`fs.ts:904`），实现设置的是 `name`（`fs.rs:262`）；(b) `ChildProcessExitStatus` 声明 `exit?`（`types/process.d.ts:38`、`process.ts:402`），实现返回 `code`（`process_async.rs:54-75`，现有测试 `process_tests.rs:205` 也用 `.code`）                                                                                                                                                                                                                                                                                                      | 见左                                                                                               | probe：`entry fileName=undefined name=a.txt`；`{"success":true,"code":0} exit=undefined`。Deno 用 `code`（`40_process.js:83-87`），被信号杀死时为 `128+signal`                                                                                                                                                                        | d.ts 改成 `name` 和 `code`；CI 里加一个 tsc 类型测试               |
| J4  | Medium           | **dispose 不幂等**：`using` / `await using` 加上显式 `close()` / `wait()` 会在离开作用域时抛错。`[Symbol.dispose]` 调 `close()`，而 `close()` 里有 assert                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | `fs.ts:751-771`；`process.ts` 的 `[Symbol.asyncDispose]` 调 `wait()`，`wait()` 断言 `!isNil(#rid)` | probe p2/p3：`using+close threw: Error: fs.File is already closed!`；`await using + wait threw: Error: process.ChildProcess is already finished!`。注意 `using … ; await c.wait()` 正是 JSDoc 推荐的写法。Deno `ext/fs/30_fs.js:789-791` 用 `core.tryClose(this.#rid)`；`ext/process/40_process.js:577-583` 先 try SIGTERM 并忽略错误 | dispose 发现已关闭/已结束时直接返回                                |
| J5  | High             | **`stdin: "piped"` 只能接受、无法使用**，可能永久挂起并让 `:q` 卡死：`ChildProcess` 只保存了 `#stdinRid`，没有 stdin 的 getter，也没有写入或关闭方法（d.ts 只有 stdout/stderr）；`command.rs:103,107` 把 `ChildStdin` 放进资源表，并且永不移除（H3）                                                                                                                                                                                                                                                                                                                                                                                                       | `process.ts`；`process/command.rs:103,107`                                                         | 读代码 + probe p3 的 `has stdin getter: false`（挂起本身没有实测，因为会卡住测试）。管道写端一直保持打开，`cat` / `sort` / `jq` 这类读 stdin 的子进程永远等不到 EOF，于是 `wait()` 永不返回；它是 `Blocked` 操作，`:q` 也会挂住。Deno 的 `ChildProcess.stdin` 是 `WritableStream`（`40_process.js:448`）                              | 至少 spawn 后立即 drop `ChildStdin`，或者提供 `stdin.write/close`  |
| J6  | Medium           | **`detached` 选项文档里有、代码里没实现**：TS 会校验该选项，文档写"当前进程退出后继续运行"；Rust 侧只解析（`process.rs:43-44`）并存进 `command.rs:44`，`spawn_child_process` 从来不读                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | `process.ts:61,77,350-357`                                                                         | 读代码                                                                                                                                                                                                                                                                                                                                | 实现（`setsid` / process_group，配合 H3 的退出策略）或删掉这个选项 |
| J7  | Medium           | **`env` 类型允许 `undefined/null`，实现却直接抛错**：d.ts 声明 `Record<string, string\|undefined\|null>`，`process.rs:46-51` 用 `env.props::<String,String>()` 读取                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | `types/process.d.ts:31`；`process.rs:46-51`                                                        | probe p3：`TypeError: Error converting from js 'undefined' into type 'string'`，null 相同。Node `lib/child_process.js:768` 会跳过 nullish 项                                                                                                                                                                                          | 跳过 nullish，或者把类型收紧为 `Record<string,string>`             |
| J8  | Medium           | **子进程输出不是合法 UTF-8 时 `text()` 整体 reject**，已经读到的输出全部丢失                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | `process_async.rs:112,119`（`read_to_string`）                                                     | probe p3：`printf '\377abc'` → `Failed to read child process stdio rid:12: stream did not contain valid UTF-8.`。git / grep 的二进制或本地编码输出都会碰到。Deno `40_process.js:625-628` 先收集字节，再 TextDecoder lossy 解码                                                                                                        | 先 `read_to_end` 再 `from_utf8_lossy`，另外提供 `bytes()`          |
| J9  | Low              | **JSDoc 示例本身跑不通**：`fs.ts:779` 写 `file.isDisposed()`，但 `isDisposed` 是 getter（`:784`）；`process.ts:218-221` 在块作用域外使用 `usedChild`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | 见左                                                                                               | probe：`TypeError: not a function`；ReferenceError                                                                                                                                                                                                                                                                                    | 修文档，最好把示例加进测试                                         |
| J10 | Low              | 数值与资源细节：(a) `buf.rs` 的 `write_sync(buf_id: Coerced<i32>)` 按 2³² 回绕，TS 只检查了 `Number.isInteger`，所以 `buf.writeSync(2**32+1)` 会写到 buffer 1；返回值 `n as i32` 超过 2GB 变负数；(b) `fs_read_dir_next_s` 在 blocking 线程里**持有全局 `resource_table` 锁**的同时执行 `rd.next()` / `file_type()` 这类 I/O，慢文件系统上会让主线程的所有资源操作一起卡住；文件名经过 `to_string_lossy`（`js/binding/fs/internal.rs:364`）后，非 UTF-8 的名字无法再拿去打开；(c) `process.rs:66-72` 注释说"回退到 builder 默认值"，实际回退的是 `Stdio::Null`（TS 已校验，仅注释错误）；(d) `TextEncoder.encode()` 不传参数时断言失败（`00__web.ts:40-41`），规范要求默认值为 `""` | `binding/buf.rs`；`js/binding/fs/internal.rs:355-376`；`process.rs:66-72`；`00__web.ts:40-41`                    | 读代码                                                                                                                                                                                                                                                                                                                                | 逐项修，(b) 与 C2 的"in-flight 计数"一起改                         |

**对已有条目的核对**（子评审重新核对了第一轮条目，行号全部准确，下列为更正/补充）：

- C2：除上面的 J1 外，`fs_close_s:195` 的 `debug_assert!` 与"不检查资源类型"也是同一类问题；`debug` 下的表现已在 §4.1 中修正。
- H3：除泄漏和 `Mutex` 外，还有 **J5（stdin 不可用）** 和 **J6（`detached` 未实现）**，一起处理；B16 补充：`syntax.rs:552-570` 在 C 编译期间一直持有 loader 的 `Mutex`，此时 `opt` 里 `syntaxParserLibPath` 的 getter/setter 去拿同一把锁，主线程会卡住（只读了代码，没有实测）。
- §4.4：`clearInterval(undefined)` 同样会抛错（`00__web.ts:399`），不只 `clearTimeout`；`setInterval` 的 wrapper 在 `:433`。
- E5：`syn.rs:106-108` 应为 **`:108-109`**。

### 4.7 Ex 命令系统（`:` 命令，第二轮新增）

> 范围：`rsvim_core/src/js/command.rs`、`rsvim_core/src/js/command/**`、`binding/cmd.rs`、`src/cmd.ts`、`state/fsm/cmdline_ex.rs`、`evloop.rs` 的 `process_js_message`。整体设计是好的（`CommandManager::clear` 在 `JsRuntime::drop` 里调用，保证 `Persistent` 先于 runtime 释放；异步回调的 rejection 交给 `JsRuntime::flush_rejections`），问题集中在**文档承诺了但没有实现**的属性上。

| #   | 严重度 | 问题                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | 位置                                                                 | 说明与修复                                                                                                                                                                                                   |
| --- | ------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| M9  | Medium | **`nargs` 和 `bang` 属性只存不检查**：`types/cmd.d.ts:9` 文档化了 `nargs?: "0" \| "1" \| "*" \| "+" \| "?"`，但 `rg nargs rsvim_core/src` 在 `binding/cmd.rs`、`command/attr.rs` 和测试之外**没有任何命中**。`CommandManager::parse`（`js/command.rs:259-320`）剥掉结尾的 `!` 并按空白切分参数，完全不看 `nargs`——默认值 `"0"` 的命令照样会收到参数。`bang` 只被塞进 ctx 对象（`js/command.rs:108` `object.set("bang", self.bang)`、`:279`），也不会因为命令没声明 `bang` 而报错 | `js/command.rs:259-320`；`command/attr.rs`                          | 在 `parse` 之后按 `nargs` 校验参数个数，错误走 `TheErr`（"Wrong number of arguments"，对齐 Vim 的 E471/E488）；未声明 `bang` 的命令收到 `!` 时报错。否则要把这两个字段从 d.ts 里删掉，不要给用户一个假的契约 |
| M10 | Low    | **空命令 `:⏎` 报 "Command `` not found."**：输入内容在 `state/fsm/cmdline_ex.rs:184` 被 `trim()`，空串经 `ExCommandReq`（`:96-118`）送出，`parse` 返回 `None`，变成 `TheErr::CommandNotFound("")`（`err.rs:60-61`，`evloop.rs:275-281` 显示）                                                                                                                                                                                                                                      | `cmdline_ex.rs:184`；`err.rs:60-61`                                  | Vim 对空命令是 no-op。在 `cmdline_ex` 里 trim 后为空就直接回 normal mode，不发请求                                                                                                                           |
| M11 | Low    | **`cmd.create` 的名字校验只在 TS 层**：`src/cmd.ts:75-95` 用 `/^[A-Za-z_!][A-Za-z0-9_!]*$/`，Rust 侧 `binding/cmd.rs:98-125` 接受任意字符串；而 `parse()` 会先弹掉结尾的 `!` 作为 bang，所以名字里带结尾 `!` 的命令（如 `"w!"`）**永远无法按名字触发**，但 `cmd.ts:44` 的文档说 `!` 允许出现在名字里。用户命令的参数按空白切分，不支持引号                                                                                                                                         | `cmd.ts:44,75-95`；`binding/cmd.rs:98-125`；`js/command.rs:297-309` | 两侧用同一份规则（Rust 侧也校验，因为 M8 让脚本可以绕过 TS）；正则里去掉结尾 `!` 或在文档里写明；参数拆分可以参照 Vim 的 `<f-args>` 规则                                                                     |

其他观察（不单列条目）：

- `rsvim_cli` 的命令行选项只有 `-V/--version` 和 `file: Vec<PathBuf>`（`rsvim_core/src/cli.rs`），没有 `-c`、`--clean`、`-u`、`--headless`，这使得**配置出错时没有逃生口**（`rsvim --clean` 是 Vim/Neovim 用户的第一反应），也使得自动化测试只能走 pty。建议至少补 `-u <config>` 与 `--clean`。
- `Rsvim::process_terminal_event`（`evloop.rs:666-699`）通过 `event_may_change_state`（`:1078-1083`）跳过 Mouse / Focus 事件引起的重绘，但终端初始化仍然开启了 `?1003h` 全部鼠标移动上报——大量无用的唤醒（每次鼠标移动都会让 loop 转一圈再丢弃）。要么真正处理鼠标，要么不要开 `?1003h`。[Low/Perf]
- 原 `core_modules.rs` 中的失效链接已随 `ca48107` 的合并修复，`CORE_MODULES` 现在位于 `js/module/core_loader.rs:23-55`。`rsvim:` 核心模块与 `00__web`（全局引导，单独 bundle）的划分值得在 `DEVELOPMENT.md` 里写一句。

---

## 5. 编辑器核心

### 5.1 buf / text / undo / syntax / hl

> 本节以子评审 A 的报告为基础，标 **[repro]** 的条目子评审都在 `/tmp` 下的独立 crate 中实际跑过（链接真实的 `rsvim_core` 或者等价的 ropey + tree-sitter 0.27 环境）。我抽查了 B4（`unicode.rs` 的 `_ => unreachable!()` 紧跟在 `US` 之后，而 `is_ascii_control()` 包含 0x7F）和 B5（`n_chars_to_left` 比较的是 `rope[i]` 和 `rope[i-1]`），两条都成立。**release 是 `panic = "abort"`，下面每一个 panic 都等于"编辑器退出 + 未保存数据丢失"。**

**B1 [Critical] 跨行向前删除后宽度缓存过期，进而 panic。** `buf/text.rs:673-684`（`reset_cache_after_edit`）+ `buf/text/cidx.rs:126`。`remove(line, eol_char, +1)` 删掉了 `\n` 后，光标仍在同一行，所以只走"同一行"分支，只截断了当前行的 `ColumnIndex`。可下面所有行都整体上移了一行，它们的缓存却仍挂在旧行号上。下一次查宽度时，`_build_cache` 用过期的长度调用 `chars_at`，就会越界 panic。

- **[repro]** 文本 `"a\nbbbbbbbbbb\nc\n"`：先 `width_before(1,11)`，再 `remove(0,1,1)`，再 `width_before(1,1)`，得到 panic "char index 11, RopeSlice char length 2"。如果过期缓存比新行短，则不会 panic，而是**静默算错**宽度。
- **编辑器内触发**：插入模式下在行尾按 `<Del>`，视口重新同步下方可见行时就会中招。
- **修复**：只要编辑改变了 `len_lines()`，或者删除范围包含换行，就 `retain(|l| *l < line_idx)`。`_build_cache` 遇到过期条目时应重置而不是 panic。

**B2 [Critical] 插入时 tree-sitter 的 `InputEdit` 是在旧 rope 上算的。** `syntax.rs:1012-1039`，调用方 `state/fsm/insert.rs:237-241`、`normal.rs:243-247` 在**编辑之前**调用。`new_end_byte/new_end_position` 取的是旧 rope 中光标后 n 个字符，而不是插入的 payload。只要插入文本和原光标后字符的 UTF-8 长度不同（ASCII 和 CJK 交替输入），字节增量就是错的；在行尾输入时位置会变成 `(row+1, 0)`。

- **[repro]** 在 Rust 文件的 `"中中中"` 里输入 `y`：增量解析得到的树和全量重新解析的不一致（34 个节点对 28 个），13 个高亮 capture 的行列会让 `convert_ts_point/convert_ts_byte` 越界。release 下 `debug_assert` 被编译掉，ropey 会在 blocking 任务里 panic。
- **为什么测试没拦住**：现有 `syntax_tests` 只比较 S-expression，从不比较位置，也没有"增量解析 vs 全量解析"的对照。
- **修复**：在插入**之后**计算，`new_end_byte = start_byte + payload.len()`，`new_end_position` 通过扫描 payload 里的 `\n` 得到。
- 同类问题：`syntax.rs:959-962` 对末尾之后的位置返回 `(len_lines(), 0)`，应该是"最后一行 + 字节列"。

**B3 [Critical] ropey 的行模型和 tree-sitter 的行模型不一致。** `syntax.rs:1136-1143`、`:958-973`。`rsvim_core` 默认开启的 `unicode` feature 打开了 `ropey/unicode_lines`，于是 ropey 会把 CR、VT、FF、NEL、U+2028、U+2029 都当作换行，而 tree-sitter 只认 `\n`。代码把 `point.row` 当成 rope 行号使用。

- **[repro]** C 源码 `"int a;\x0cint bbbbbb;\n"`（GNU 源码里常见的换页符）：capture 位于 ts 第 0 行第 11 列，而 rope 第 0 行只有 7 字节，越界 panic。注释里出现孤立的 `\r` 也会触发。即使不 panic，高亮也会画错行。
- **修复**：ropey 关掉额外的换行 feature，只认 LF（与 tree-sitter 一致，CRLF 仍然正常工作）；或者 char 和 `Point` 之间的换算自己按 `\n` 来算。

**B4 [Critical] DEL 字符（0x7F）命中 `unreachable!()`。** `buf/unicode.rs:65,78-86,103-113`。`'\x7f'.is_ascii_control()` 为 true，但 `AsciiControlCodeFormatter` 只覆盖了 0x00-0x1F。**[repro]** `char_width(&opts, '\x7f')` 会 panic。**打开或渲染任何含 0x7F 字节的文件**都会崩溃。修复：补上 `DEL => "^?"`。顺带修三处：SO/SI 写成了 `"^0"`（数字零）和 `"^N"`（应为 `^N`/`^O`）；LF 用了 `writeln!`，会多输出一个换行。

**B5 [High] CRLF 文件在行首按 Backspace 只删掉 `\n`。** `buf/text.rs:751-775`（`n_chars_to_left`）检查的是 `rope[i]` 和 `rope[i-1]`（光标下的字符和它前一个），应该检查 `rope[i-1]` 和 `rope[i-2]`。**[repro]** `"ab\r\ncd\r\n"` 执行 `remove(1,0,-1)` 得到 `"ab\rcd\r\n"`：光标不动，第一次 Backspace 看起来"没反应"，文件里还留下一个孤立的 CR，而它又会触发 B3。**Windows 默认 `ff=dos`，所以每一次行首退格都会中招。**

**B6 [High] `fix_end_of_line` 在 `insert/remove` 内部悄悄改 rope。** `buf/text.rs:600-634,738-740,895-897`。**[repro]** 往空 rope 插入 `"x"`，实际得到 `"x\n"`（多了 1 个字符）；对 `"abc\n"` 执行 `remove(0,3,1)` 返回 `Some((0,3))`，但 rope 实际没变。调用方据此记录的 undo 和 tree-sitter `InputEdit` 都只包含"请求的"改动，**undo 历史、语法树和真实文本从此发生漂移**。修复：像 Vim 那样只在写盘时应用 fixeol，或者让 `Text` 返回实际应用的完整增量。

| #   | 严重度                                          | 问题                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | 位置                                                                     |
| --- | ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| B7  | Medium（潜伏：生产代码还没有调用 `Undo::undo`） | `i = commit_idx; while i >= commit_idx` 只循环一次，只回退了一条记录，却把 `drain(commit_idx..)` 的全部记录移进 redo 栈；合并规则假设的是删除前坐标，调用方传的却是删除后坐标（对 "Hello, World!" 连续 Del 再 undo，恢复出来的字符顺序是错的）；合并时不更新 `cursor_char_idx_after`；`undo` 直接改裸 `&mut Rope`，绕过了 `Text` 缓存、语法编辑和 `editing_version`；新编辑不清空 redo 栈；100 的上限按"记录"算而不是按"提交"算                                                                                                                             | `buf/undo.rs:114-133,166-170,231-262`                                    |
| B8  | Medium                                          | 没有零宽字符和 grapheme 处理：U+0301、U+200D、U+FE0F、U+200B、U+0085 都按宽度 1 计算（**[repro]**），NFD 重音、ZWJ emoji、VS16 会让光标和后续文本错位，组合字符被画在单独的格子里；**tab 固定占 `tab_stop` 格，而不是对齐到下一个 tab stop**，行中间的 tab 显示效果和 vim/cat/终端都不一样；C1 控制字符和 bidi override 原样输出到终端（终端注入风险）                                                                                                                                                                                                      | `buf/unicode.rs:77-99`                                                   |
| B9  | Medium                                          | **编码与文件格式**：读取时不检测 `fileformat`，写入时也不应用，Linux 上在 CRLF 文件里回车会插入 LF，导致换行符混杂；`String::from_utf8_lossy` 把非法字节静默替换成 U+FFFD，`:w` 再写回去，**非 UTF-8 / 二进制文件会被破坏**；UTF-8 BOM 作为可见字符留在文本里；`std::fs::write` 不是原子写（没有临时文件 + rename），也不检查 mtime                                                                                                                                                                                                                         | `buf.rs:405-470`                                                         |
| B10 | Medium（性能）                                  | 基本上每次按键都会触发：`rope.to_string()` 全量复制，没有用 `parse_with_options` 按 chunk 读取；highlight query 跑整棵树（`set_byte_range(0..MAX)`）；每个 capture 都 new 一个 100+ 字节的结构放进新的 HashMap；没有取消或超时；旧 map 在持有 BufferManager + Buffer 锁时析构；`Query::new` 每个 buffer 都在主线程重新编译一次。建议：每个 grammar 缓存一个 `Arc<Query>`，只 query `tree.changed_ranges()` 或视口范围，用 rope 实现 `TextProvider`                                                                                                          | `syntax.rs:175-180,924-948,1074,1112,1176-1257`；`evloop.rs:794-801`     |
| B11 | Medium                                          | 高亮 capture 只以起点为键，draw 只跟踪一个 `last_hl_capture`：起点在视口上方或水平滚动区左侧的多行 capture（块注释、多行字符串）**永远不会上色**；嵌套 capture（字符串里的 escape）会提前结束父级的颜色；名字只做精确匹配，没有按点号回退（`@function.method`、`punctuation.bracket` 拿不到颜色）                                                                                                                                                                                                                                                           | `syntax.rs:96-110`；`ui/viewport/draw.rs:41-43,153-212`                  |
| B12 | Medium                                          | 宽度索引的内存：每个字符一个 `Vec<usize>` 元素加一个 `BTreeMap` 条目，cache miss 时还 `with_capacity(len_chars)`，50MB 的单行文件建索引后会到 GB 级别；`width2char` 是多余的，`char2width` 单调，二分查找就够了                                                                                                                                                                                                                                                                                                                                             | `cidx.rs:53-75,440-442`；`text.rs:330-336`                               |
| B13 | Medium                                          | grammar 加载失败（比如用户自己编译的 grammar ABI 不匹配）会**直接导致文件打不开**（`_make_syntax_by_file_ext(..)?`），而且这正是 C4 的另一条触发路径。应该退化为无语法高亮并给出警告。与此相反，query 编译错误却被 `Syntax::new` 静默吞掉了                                                                                                                                                                                                                                                                                                                 | `buf.rs:291,420`；`syntax.rs:175-180`                                    |
| B14 | Low                                             | `hl.rs:230-246` 按字节切片 `&s[0..2]`，`"#aé000"` 会在字符边界上 panic（目前只解析内置主题，属于潜伏问题）；遇到白名单之外的 Helix 主题键整个主题就失败；buffer 持有创建时的 colorscheme `Arc`，之后切换主题对它无效                                                                                                                                                                                                                                                                                                                                        | `hl.rs:230-246,289-293,413-416`                                          |
| B15 | Low                                             | `rsvim a.txt a.txt` 只有 `debug_assert` 防护，release 下会给同一个文件建两个 buffer；`BufferManager::remove` 不清理 `buffers_by_path`                                                                                                                                                                                                                                                                                                                                                                                                                       | `buf.rs:271-275,491-493`                                                 |
| B16 | Low                                             | `async_load_grammar` 在 async 任务里做阻塞的 C 编译和 dlopen，还持有 std Mutex，会占住一个 tokio worker（`syn.rs:148-150` 的注释说法有误）；unwind 配置下解析任务 panic 后 `parsing = true` 永远不会复位，该 buffer 的高亮从此停止                                                                                                                                                                                                                                                                                                                          | `syntax.rs:552-570`；`evloop.rs:784-823`                                 |
| B17 | Low                                             | `set_options` 不让宽度缓存失效（改 `tabstop` 后宽度过期）；buffer 创建时复制一份选项，JS 侧的 `opt.tabStop` 只影响之后新建的 buffer；LRU 容量按创建时的画布大小确定，`resize_cached_lines` 是死代码；`is_eol_on_rope_line` / `n_chars_to_*` 每个字符都 `format!` 一次；cmdline 的 `Text` 默认 `fix_end_of_line = true`，输入第一个键后就多出一个 `\n`，只靠 `.trim()` 掩盖                                                                                                                                                                                  | `text.rs:199-229,313-315,763-791`；`cache.rs:68-70`；`cmdltext.rs:27-30` |
| B18 | High                                            | **读文件没有常规文件检查、没有大小上限，且在主线程同步阻塞**：`read_file` 先 `metadata` 再 `std::fs::read(filename)`（`buf.rs:405-406`），不判断 `is_file()`。FIFO 会在 `open` 处永久阻塞整个编辑器；`/dev/zero` 之类的无限流会一直读到 OOM；大文件峰值内存约为文件的 2 倍再加 rope（`fs::read` 的 Vec + 非法字节时 `from_utf8_lossy` 的 `Cow::Owned` + `RopeBuilder`）；目录的 `metadata` 成功但 `fs::read` 返回 EISDIR，走 C4。修复：`metadata.is_file()` + 大小阈值，非常规文件直接报错；读文件挪到后台任务                                              | `buf.rs:399-440`                                                         |
| B19 | Medium                                          | **ropey 的行分隔符与编辑器自己的 EOL 判断不一致（B3 的编辑器侧）**：默认 feature `unicode`（`rsvim_core/Cargo.toml:22`）打开 `ropey/unicode_lines`，ropey 把 CR、VT、FF、NEL、LS、PS 都当作行分隔符；但 `is_eol_on_rope_line` / `is_eol_on_rope`（`text.rs:190-232`）和 `n_chars_to_*`（`:751-799`）只认 `\n`、`\r\n`、`\r`。含 FF / VT / NEL / LS / PS 的文件，ropey 在这些字符处切行，但行尾这个字符不被当作 EOL，会被渲染成 `^L` 之类的控制字符，`restore_eol` 的判断也会和 rope 的行结构错位。修复：关闭 `unicode_lines`（只保留 LF / CRLF），同时修 B3 | `text.rs:190-232,751-799`；`Cargo.toml:22`                               |
| B20 | Medium                                          | **`convert_edit_char_to_point` 在末尾位置的行号多 1（B2 的补充）**：`absolute_char_idx >= rope.len_chars()` 时取 `row = rope.len_lines(), column = 0`（`syntax.rs:959-962`）。tree-sitter 的末尾位置应是 `(len_lines()-1, 末行字节数)`，文件以 `\n` 结尾时是 `(len_lines()-1, 0)`，所以两种情况都越界一行。与 B2 叠加：InputEdit 在旧 rope 上算，在文件末尾输入时 `new_end_position` 总是落进这个分支                                                                                                                                                       | `syntax.rs:958-962`                                                      |

**第二轮核对结果（B2、B6–B17，读代码；B1、B3、B4、B5 由我亲自核对）**

| ID  | 结果 | 当前准确位置                                                                                                                              | 更正 / 补充                                                                                                                      |
| --- | ---- | ----------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| B2  | 成立 | `syntax.rs:1012-1039`；`insert.rs` 的 payload 分支约 `:248-252`、`normal.rs:243-247`，都先于 `cursor_ops::cursor_insert`（约 `:255`）调用 | 另见新条目 B20                                                                                                                   |
| B6  | 成立 | `text.rs:598-634`（`restore_eol_at_end_if_not_exist` 直接 `rope_mut().insert`）；`insert` 内 `:737-740`，`remove` 内 `:894-897`           | 未重跑 repro，机制由代码确认；`fix_end_of_line` 默认 `true`（`buf/opt.rs:22`）                                                   |
| B7  | 成立 | `undo.rs:114-133,166-170`；`undo()` 约 `:226-262`                                                                                         | `rg` 确认生产代码**没有**调用 `Undo::undo`，也没有 redo 的实现，所以只是潜伏问题，汇总时不应当作用户可触发的问题                 |
| B8  | 成立 | `unicode.rs:77-99`（`char_width`）、`102-119`（`char_symbol`）                                                                            | Tab 固定为 `tab_stop`；非控制字符只按 EastAsianWidth 映射                                                                        |
| B9  | 成立 | `buf.rs:399-440`（`read_file`）、`:442-469`（`write_file`）                                                                                | 见下面"写路径"                                                                                                                   |
| B10 | 成立 | `syntax.rs:175-180`、`923-948`、`_parse` 约 `:1065-1112`                                                                                  | 每次 `payload.to_string()` 全量复制；每个 buffer 都重新 `Query::new`                                                             |
| B11 | 成立 | `syntax.rs:96-110`；`draw.rs:41-43,153-212`                                                                                               | draw 只有一个 `last_hl_capture`，只在起点精确命中时更新，名字精确匹配                                                            |
| B12 | 成立 | `cidx.rs:53-75`；`truncate_since_char` 约 `:433-445`                                                                                      | `truncate(char_idx.saturating_sub(1))` 是保守地多截一位，不是 bug                                                                |
| B13 | 成立 | `buf.rs:291,420`；`syntax.rs:175-180`                                                                                                     | query 编译错误被 `.map(...).unwrap_or(None)` 吞掉，已亲自核对；grammar 查询文件读取失败也被 `.ok()` 静默（`syntax.rs:~415-440`） |
| B14 | 成立 | `hl.rs:230-246`                                                                                                                           | `s.len() == 7` 比较的是**字节数**，`"#aé000"` 恰好 7 字节，`&s[0..2]` 切在 `é` 中间会 panic，已亲自核对                          |
| B15 | 成立 | `buf.rs:271-275`（只有 `debug_assert`）、`491-493`（`remove` 只删 `buffers`，不动 `buffers_by_path`）                                     | —                                                                                                                                |
| B16 | 成立 | `syntax.rs:552-570`（async fn 里持 `lock!(self.loader)` 同步编译）；`evloop.rs:738-834`；`syn.rs:146-150` 的注释                          | `set_is_parsing(true)` 在`evloop.rs:763`，复位只在闭包末尾（`evloop.rs:801`）且仅当 `syn.id() == syn_id`，闭包内 panic 则永不复位            |
| B17 | 成立 | `text.rs:189-231,313-315`（`set_options` 只赋值，不清缓存）、`759-799`；`cache.rs:68-70`；`cmdltext.rs:27-30`                             | cmdline 的 `Text` 用默认 `BufferOptions`，`fix_end_of_line` 默认 `true`，已亲自核对                                              |

**写路径与 fileEncoding（第二轮新增，读代码）**

- `FileEncodingOption` 只有 `Utf8` 一个变体（`opt/file_encoding.rs:12-14`）：读时 `match` 只有一个分支，写时完全不看这个选项。选项是摆设，但无害。
- `write_file` 用 `std::fs::write(abs_filename)` 对已有文件原地 `O_TRUNC` 写：权限、属主、硬链接都保留；符号链接写穿到目标，悬空链接会创建目标（`absolutize` 不解析符号链接）；目录不存在返回 `SaveBufferFailed`，无名 buffer 返回 `BufferNoName`（`buf.rs:351-363`），都不会 panic。
- 缺点：写失败（磁盘满、EIO）时文件**已经被截断**，数据丢失。这是 B9"非原子写"的具体后果，建议改成"临时文件 + rename，并保留原权限"。
- B9 的更正：第一轮说"Linux 上在 CRLF 文件里回车会插入 LF"，子评审认为这"只在 `file_format` 为 LF 时成立"。核对后两者是同一个条件：`FILE_FORMAT` 在非 Windows 上默认就是 `Unix`（`buf/opt.rs:18-21`），回车按 option 而不是按文件实际格式插入（`insert.rs:233`），所以第一轮的说法**成立**，只是应写明"因为读取时不检测文件实际的 fileformat"。

**grammar 加载的信任边界（读代码，没有发现额外提权）**：`syn.loadParser({grammarPath})` 的路径来自 JS（`syn.rs:103-120`）；`syntax.rs:370-398` 对 `tree-sitter.json` 里的 path / highlights / tags / injections 用 `grammar_path.join(x)`，x 是绝对路径或带 `..` 时会逃出 grammar 目录。但 grammar 仓库本身就是用户指定、被 C 编译器编译并 `dlopen` 的，信任边界相同；符号名和库名由 `tree_sitter_loader` 依 `grammar.json` 构造，本仓库没有自己拼接符号名，没发现注入点。语法解析的版本门控是正确的：每个 `SyntaxEdit` 携带当时的 rope 快照，`_parse` 解析最后一个 update 并返回对应 version，`syn.id()` 不一致时丢弃结果；`process_syntax_edit_request` 的锁顺序（buffer_manager → buffer）与工作线程一致，没发现死锁。

**本轮没有覆盖**：`hl.rs` 除 B14 外只读了颜色解析，主题解析的其余部分没有深查；undo 坐标与语法编辑的交互（生产代码没有调用 `undo`，只在 B7 层面提及）；没有重跑 B1–B17 的 repro。子评审报告里的 "B18（DEL 导致 panic）" 和 "B22（SO 渲染成 `^0`）" 与第一轮 B4 重复，已并入 B4，不再单列。

**这些 bug 背后的测试缺口**：没有跨行向前删除、CRLF 退格、含 DEL/FF/孤立 CR 内容的测试，也没有多条记录的 `undo()` 测试；语法测试从不断言位置，也不做增量 vs 全量的对照。

**值得保留**：`Text` 隐藏了 `rope_mut`，所有修改都经过一个会重置缓存的入口，bug 出在失效规则上而不是结构上；前缀宽度索引懒构建并受 LRU 约束，`clone_line` 只复制窗口容量内的内容，超长行的渲染开销可控；语法解析对每个 buffer 是 single-flight 的（`parsing` 标志 + 按序排空的编辑队列），使用 O(1) 的 rope 快照，并用 `Syntax` id 丢弃过期结果，是加入取消和版本门控的良好基础。

### 5.2 ui / viewport / canvas / state

> 由子评审 B 完成。我抽查了 U1（probe 3 在 80x24 终端下复现）、U2（读 `draw.rs` / `canvas.rs` 核实）、U3、U5、U10 的代码位置。

#### U1 [Critical] 可编辑 widget 视口为空时 panic（C3 的根因）

**coredump 证据**：9 个 dump 栈完全相同：`CmdlineEx::cursor_insert`（`cmdline_ex.rs:231`）→ `cursor_ops::cursor_insert`（:522）→ `_update_viewport_after_text_changed`（:390）→ `raw_cursor_viewport_move_to`（:275）。它们都是 debug 构建（`can_unwind: true`），并且跨越了两个历史 evloop 版本（`EventLoop::run` 和 `Rsvim::step`），所以**不是 arch2 引入的回归**。有一个 dump 的时间戳距离 `log::init()` 创建日志文件只有 56 ms，说明按键在启动之前就已经排在队列里了（脚本、PTY harness 或预输入）。

**触发条件**：`sync::sync` 只在 `size.is_zero()`（宽或高为 0，`sync.rs:57-59`）时返回 `0..0`。这时 `cursor_ops.rs:273` 算出 `min(line, 0.saturating_sub(1)) = 0`，:275 断言 `0 < 0` 失败。有两条链会产生零尺寸：

- **链 B：任意终端尺寸，每个用户都会碰到。** cmdline 输入框的视口总是在它处于 `Display::None` 时计算：一是创建时（`widget/cmdline.rs:60`，面板初始隐藏），二是每次退出 cmdline 模式时（`cmdline_ex.rs:147` 先隐藏输入框，:185 的 `cmdline_clear_input` 再按隐藏后的 0x0 尺寸重算视口，见 `cmdline_ops.rs:75-78`）。`normal.rs:131` 的 `cmdline_show_input()` 只改布局，不刷新 `input_viewport`。这时按 `←` / `→` / Home / End 进入 `cursor_move`，`search` 得到 `(0,0)`，和旧起点相同，于是不滚动，直接复用空视口，走到 :275。如果先输入字符，bug 会被掩盖，因为插入路径会按正确的尺寸重算视口。**probe 3（80x24，按 `:` 再按 `←`）复现，panic 信息与 coredump 一致。**
- **链 A：与 dump 栈吻合。** `evloop.rs:399` 直接使用 `crossterm::terminal::size()`，不做校验；没有设置 winsize 的 PTY 会报告 0 行或 0 列。根 grid `[fr(1), length(1)]` 被截断后，cmdline 行高变成 0（列数 ≤1 时输入框宽度变成 0）。而且所有 FSM 都忽略 `Event::Resize`（U3），即使几毫秒后尺寸恢复，rsvim 也不会更新。这时按 `:` 再输入任意字符，就会经 `cursor_insert` 走到 :275。子评审 B 在 80x0、0x24、1x24 下都复现了；80x1 下 Normal `j` 或 Insert 输入同样会触发（窗口分到 0 行）；2x24 下 panic 在 `viewport.rs:328`。"这些 dump 来自零尺寸 PTY"是根据 56 ms 时间差做的**推断**，仓库里没有对应的 harness。

**release 构建**：:275-276 会被编译掉，:278 的 `rope().line(0)` 也不会 panic，失败点下移一层：:300 → `CursorViewport::from_position` → `viewport.rs:231` 的 `viewport.lines().get(&line_idx).unwrap()` 对空 map 做 unwrap → panic hook 写 dump → `panic="abort"` 触发 SIGABRT。**所以 release 用户按 `:` 再按 `←` 同样会直接崩溃**，而不是静默出错。

**修复（按顺序）**：

1. 布局变化后重新同步输入框视口。新增 `cmdline_refresh_input(tree, &cmdline_text)`，内容是 `Viewport::view(opts, input, editable_actual_shape.size(), 0, 0)` 加 `CursorViewport::from_top_left`，在 `normal.rs:131` 之后调用。`_goto_normal_mode_impl` 里先清空再隐藏，或者干脆不为隐藏的 widget 计算视口。长期应由 `Tree` 在节点 actual shape 改变时（布局切换、resize、将来的分屏）统一重算可编辑视口。
2. 光标代码容忍空视口。`raw_cursor_viewport_move_to` 开头加 `if viewport.is_empty()` 分支：按 buffer 夹紧行号，设置 `CursorViewport::new(line, char, 0, 0)` 后返回。`from_position` 用 `let Some(..) else` 代替 `unwrap`。行号按 buffer 夹紧，而不是按 `viewport.end_line_idx()`。
3. 启动时校验终端尺寸（回退到 80x24，或者低于 2x2 时拒绝启动），并实现 resize（U3）。
4. 回归测试：`:` 之后 `cursor_move(Left)`；80x0 / 0x24 / 1x24 下的 cmdline 插入；80x1 下的 Normal `j`。

#### U2 [High] 宽字符、Tab、控制字符在终端上多占列（H10）

`draw.rs:216-229` 对宽度大于 1 的字符写入"symbol 格 + (width-1) 个 `Cell::empty()` 续接格"，这个模型本身没问题。但 `canvas.rs:236-242` 生成 shader 时把所有 symbol 为空的格子都输出成 `" "`，续接格也不例外。于是 `["好", "", "a"]` 会输出 `"好 a"`：3 个格子占了 4 列。

- 每个 CJK 字符或 emoji 多占 1 列，`^A` 多占 1 列。
- 每个 Tab（8 个空格的 symbol 加 7 个续接格）多占 7 列，一共 15 列。
- 后果：行溢出，光标列与文本错位，最后一行溢出时整屏滚动。打开任何含 Tab（Go、Makefile）或中文的文件都会触发。

这个 bug 由 #978 引入。测试只比较 canvas 格子，从不检查 shader 输出，所以没有发现。**修复**：续接格输出 `""`（用一个"剩余宽度"计数器，或者给 `Cell` 加 continuation 标志），只有从未绘制过的格子才输出 `" "`。再加一个测试，检查 shader 输出的列宽之和等于格子数。

#### U3 [High] 终端 resize 未实现（H11）

- `Event::Resize` 在 `normal.rs:73`、`insert.rs:64`、`cmdline_ex.rs:62` 都被映射为 `None`。
- canvas 和根节点的 `length(w/h)` 在启动时就固定了（`evloop.rs:329-346`）。
- `Text::resize_cached_lines` 是死代码。
- `event_may_change_state`（`evloop.rs:1078`）仍然会因为 resize 触发一次什么都没变的重绘。

后果：调大窗口时新区域不绘制；调小时行会换行、底部滚动、画面错乱。tmux 分屏、拖动窗口都会触发。实现时要注意：滚动之后缩小到 0，会触发 `Viewport::view` 的 `debug_assert_eq!(start, start_line)`（`viewport.rs:651`），因为 sync 返回的是默认的 `0..0`。

#### U4 [Medium] "diff" 渲染器每次按键都重绘全屏

`Tree::draw`（`tree.rs:914-922`）每帧都把每个 widget 的整个区域重画一遍，所以所有格子都被标脏。`_dirty_marks_diff` 从不和 `prev_frame` 比较；`_brute_force_diff` 的文档注释说会比较，实际上也没有。结果是每次按键都要输出 W×H 个字符，外加每一段的 SGR/MoveTo，在 SSH 和 ConPTY 下代价明显。枚举里有 `BeginSynchronizedUpdate`，但从未使用。

另有一个潜在 bug（`canvas.rs:374-383`、`:391-401`）：长度为 1 的段永远不会输出（条件是 `last.x > start.x`），而且这种情况下 `start` 不会重置，所以下一段会用到错误的行和列。1 列宽的终端什么都画不出来。这个 bug 现在被全屏重绘掩盖了，一旦改成增量绘制就会暴露。

**修复**：跳过与 `prev_frame` 相同的格子；正确处理长度为 1 的段；每一帧都包在 CSI ?2026 同步输出里。

#### U5 [Medium] 忽略修饰键

`insert.rs:44`、`cmdline_ex.rs:42`、`normal.rs:39-62` 匹配 `KeyCode::Char(c)` 时不检查 modifiers：

- Ctrl-W、Ctrl-C、Alt-x 会插入 `w`、`c`、`x`。
- Normal 模式下 Ctrl-J/K/H/L 等同于 j/k/h/l，Ctrl-I/A/O 等同于 i/a/o。

没有任何 Ctrl-C 处理，生产环境的退出谓词又是 `|_| false`，唯一的退出方式就是经过 JS 的 `:q`。**一旦 JS 运行时卡住（比如 H4 的死循环），用户就无法退出。**

第二轮补充（读 crossterm 0.29 `parse.rs:78-87,99,106`）：

- raw 模式下 `\n` 被解析成 `Char('j')` + CONTROL，修饰键又被忽略，所以 Insert 里按 Ctrl-J 或**粘贴含 LF 的文本**会插入字母 `j`；Ctrl-H / W / U 同理会插入 `h` / `w` / `u`。
- 如果 ESC 和下一个键在同一次 `read` 里到达（打字快、SSH、脚本输入），crossterm 会解析成 Alt+键。例如 `<Esc>:` 会在 Insert 里插入 `:`，并且不退出 Insert。

#### U6 [Medium] 终端恢复缺口（补充 H5）

- `shutdown_raw_mode` 不恢复光标形状（`SetCursorStyle::DefaultUserShape`）和闪烁状态，退出后终端会一直保持 steady block 或 bar 光标。
- release 的 `strip=true` 让 dump 里的 backtrace 没有符号。
- panic hook 只用 `{:?}` 打印，也没有调用 `error!()`，所以 `RSVIM_LOG` 日志文件是 0 字节。

#### U7 [Medium] `_update_viewport_after_text_changed` 设计脆弱

`cursor_ops.rs:369-400` 有以下问题：

- 它用**旧**光标的 (line, char) 对着**新**文本和视口定位，而且行号是按视口夹紧的，不是按 buffer。
- 这个中间光标又决定了 `search` 走上下左右哪个分支。
- 一次插入要算三次视口（view → search → view）。
- 它同样包含 U1 的空视口崩溃。
- 顺带：`cursor_move` 的文档注释把 `include_eol` 的含义写反了（注释说 Normal 用 true、Insert 用 false，实际调用正好相反）。

**修复**：先算出目标位置，对新文本只跑一次 `search` 和一次 `view`，最后只放置一次光标。

#### Low

- **U8（第二轮实测确认，Low → Medium）wrap 模式把 `start_column` 应用到每一行**，而不只是第一行（`sync.rs:313`、`:684`）。
  - 比 `start_column` 短的行会得到空的 `rows`，draw 不推进 `row_idx`（`draw.rs:76`），后面的行整体上移。
  - 光标落到这种行上时，`viewport.rs:289/305/377` 的 `rows().first().unwrap()` 会 panic。
  - 第一轮认为 `search` 大体能规避；实测发现 `sync.rs:1922` 的 `std::cmp::max(suggest_start_column, target_cursor_start_column)` 让起始列**只增不减**，在 Insert 里连按 `<Del>` 让某行变短时恰好会保留过大的 `start_column`。
  - **实测**（release 语义，即关闭 debug 断言和溢出检查；wrap=true，终端 10x6，四行 `[a×100, "bb", "cc", d×70]`；按键 `i <End> <Left>×40 <Delete>×40`）：第 0 行缩到 60 个字符，但 `start_column` 一直停在 51，"bb"、"cc" 两行 `rows` 为空被整行隐藏，第 3 行从第 51 列开始画并上移到屏幕第 1–2 行，第 3–5 行空白。debug 构建会触发 `draw.rs:76` 的 `debug_assert_eq!(*r_idx, row_idx)`。光标移到短行时 `search` 会把 `start_column` 重置为 0，画面恢复。
  - 修复：`if line == start_line { start_column } else { 0 }`；`sync.rs:1922` 改为与"行尾反推起始列"取 min，保证起始行仍能填满窗口。
  - 另外，`sync.rs:378`、`:1796` 的 `unreachable!()` 在 release 下就是 abort，建议用零宽字符和没有结尾 EOL 的行做 fuzz。
- **U9 极小的 widget**：1 列宽的输入框在行尾"下一行"分支会触发 `debug_assert!(last_row+1 < height)`（`viewport.rs:328`，2x24 下复现）；release 下光标行会被放到只有 1 行的 widget 之外。
- **U10 z-order 反了**：`itree.rs:227-228` 用 `sorted_by_key(z).rev()`，先画 z 值高的；遍历又是广度优先，所以低 z 窗口的子节点会盖住高 z 的兄弟节点。目前所有节点都是 z=0 且互不重叠，所以无害；有了浮动窗口就会出问题。
- **U11 cmdline 模式期间 echo 的消息会丢失**：`cmdline_set_message`（`cmdline_ops.rs:24-30`）对着隐藏的 0x0 消息 widget 建立视口，`_goto_normal_mode_impl` 之后又会把它清掉。比如用户正在输入 `:` 命令时，JS 定时器调用了 `cmd.echo`。
- **U12 状态机**：
  - Visual / Select / OperatorPending / Terminal 这几个桩状态会吞掉包括 Esc 在内的所有输入，一旦进入就出不来。
  - 每个 `handle_op` 都有 `_ => unreachable!()`。
  - 零大小的状态结构体无法携带 count 或 pending key。`gg`、`dd`、`3j`、带超时的映射都需要能携带数据的状态，还需要在 FSM 前面加一层按键序列解析。
  - `scroll_off` 选项存在，但 `search` 从不读取它。
  - `opt.setWrap` / `setLineBreak` / `setTabStop` 只修改全局默认值，运行时对当前窗口不起作用。
- **U13 锁**：
  - 加锁顺序基本一致（tree → buffer、tree → cmdline_text、buffer_manager → buffer），只有 `_init_pending_messages`（`evloop.rs:648-655`）是 cmdline_text → tree。因为 `Tree` 持有 `Rc`，`Arc<Mutex<Tree>>` 是 `!Send` 的，只有主线程会访问，所以目前无害。
  - FSM 持锁期间不会运行 JS（ex 命令走 channel），这一点做得很好。
  - `WindowContent` / `CmdlineInput` 里存的 `ViewportWk` 是第二份拷贝，必须通过 `set_editable_viewport` 保持同步。如果直接调用公开的 `Window::set_viewport`，就会留下悬空的 `Weak`，`draw` 时 `upgrade().unwrap()` 会 panic。建议收窄它的可见性。
- **U14 性能与复杂度**：
  - linebreak 同步每一遍都会新建 `WordSegmenter` 并克隆每一行（`sync.rs:490-516`），而 `search` 每次按键要跑好几遍预览。
  - `sync.rs` 约 1.9k 行（nowrap/wrap/linebreak × 上/下 × 左/右，再加上反向搜索），对应 22k 行 canvas 快照测试。如果用一个"把一行排成若干屏幕行"的原语，加上 Vim 式的 `topline`/`skipcol` 滚动，再和一个简单的参考实现做随机对拍，两边的代码都能大幅缩小。e1ac962 已经在往这个方向走了。
  - 从未开启 bracketed paste，粘贴的 `:…\r` 会被当作 ex 命令执行。

#### 第二轮新增（U15–U21）

> 子评审用 probe 实测（`/tmp/rsvim-review2-probes/review_probe_tests.rs`，完整输出在 `release_semantics_output.txt`）；每个 probe 跑 debug 和"release 语义"（`CARGO_PROFILE_{TEST,DEV}_DEBUG_ASSERTIONS=false` + `OVERFLOW_CHECKS=false`）两遍。主仓库没有改动。

| #   | 严重度 | 问题                                                                                               | 位置                                                                                                                                                                                                                                                                                                                                                                     | 触发与证据                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | 修复                                                                                                                  |
| --- | ------ | -------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| U15 | High   | **空行上 `include_eol` 的夹紧越过换行符，输入的字写进下一行**                                      | `state/ops/cursor_ops.rs:131-134`：`None => std::cmp::min(x, text.rope().line(y).len_chars())`，对只有换行的行 `"\n"` 允许 `char_idx = 1`                                                                                                                                                                                                                                | Normal 下 `j` 到空行再按 `a`（`normal.rs:207-214`，Append = RightBy(1) + include_eol）；或空行上 `i` 后按 `→` / End，再输入 `Z`。**release 语义：** `["abc\n", "\n", "Zxyz\n"]`，空行不变，字插到下一行开头，**静默改错文件**；CRLF 文件同样得到 `"Zxyz\r\n"`。debug：panic 在 `cursor_ops.rs:655`（`cursor_absolute_char_idx` 的 `debug_assert_eq`）。同一根因在命令行里：`:x<BS><End>q` debug 下 panic 于 `buf/text.rs:710`，release 下输入框内容变成 `"\nq\n"`，靠 `trim()` 掩盖 | `None` 分支直接返回 0；`raw_cursor_viewport_move_to` 里断言 `char_idx` 不超过行尾 eol 的起始位置                      |
| U16 | High   | **CRLF 空行：Normal 模式光标停在 `\r` 和 `\n` 中间，插入会拆开换行符，debug / release 都无声损坏** | `cursor_ops.rs:110-113`：`None => min(x, len_chars().saturating_sub(1))`，对 `"\r\n"` 算出 1                                                                                                                                                                                                                                                                             | CRLF 文件里光标在第 1 列及以后时按 `j` 进入空行（不需要 End），再 `iZ<Esc>`：`["abcdef\r\n", "\r", "Z\n", "xyz\r\n"]`，多出一个裸 CR 行、换行符混用，没有任何断言。它又会喂给 B3（孤立 CR 被 ropey 当作换行而 tree-sitter 不认）。Windows 默认 `ff=dos`，空行很常见                                                                                                                                                                                                                 | 同 U15，`None` 分支返回 0；补 CRLF 空行单测                                                                           |
| U17 | Medium | **`j/k` 没有 curswant，且按字符下标而不是显示列移动**                                              | `cursor_ops.rs:37-70`，`_normalize_move_to` 用 `cursor_char_idx`                                                                                                                                                                                                                                                                                                         | `6l` 到第 6 个字符，`j` 到 "ab" 后在字符 1，再 `j` 到 "abcdefgh" 仍在字符 1（Vim 会回到第 6 列）。遇到 Tab / CJK 行时上下移动在视觉上错列                                                                                                                                                                                                                                                                                                                                           | 在 `CursorViewport` 或 `Window` 里保存期望的虚拟列，水平移动时更新，上下移动时用 `Text::char_at(line, width)` 换算    |
| U18 | Medium | **末尾换行之后 ropey 多出的空行被当成真实行**                                                      | `cursor_ops.rs:106,127` 用 `rope().len_lines()` 夹紧；`sync.rs:168,297,669,765` 同样                                                                                                                                                                                                                                                                                     | 两行的文件，viewport `end_line=3`，第 2 行是 `r2:[0,0)`；`jjj` 能走到第 2 行，再 `iZ` 文件就多出一行；文件末尾以下没有 `~` 填充行。现有测试断言了这个行为，可能是有意为之，但偏离 Vim 语义                                                                                                                                                                                                                                                                                          | 提供"逻辑行数"（文件以 eol 结尾时不计最后的空行），并画 `~` 填充行                                                    |
| U19 | Medium | **错误路径和信号路径不恢复终端**（H5 / U6 的补充）                                                 | `rsvim_cli/src/bin/rsvim.rs:73-79`：`init()?` / `run().await?` 出错直接返回，`shutdown()` 被跳过，但 `evloop.rs:508` 的 `writer.init()` 已开启 raw 模式 / 备用屏 / 鼠标捕获；渲染时的 IO 错误（`evloop.rs:965,1014` 的 `render_if_dirty()?`）同样走这条路；`tui.rs` 的 `shutdown_raw_mode` 先 `execute!(...)?`，**写失败就提前返回，`disable_raw_mode` 不会执行** | 整个仓库没有 SIGTERM / SIGHUP 处理。`kill <pid>` 之后终端停在 raw 模式和备用屏，`?1003` 鼠标追踪也开着，每次移动鼠标都会往 shell 里灌转义序列                                                                                                                                                                                                                                                                                                                                       | `Drop` 守卫恢复终端；`tokio::signal` 把 TERM / HUP 接到 cancellation token；shutdown 每一步都执行，最后返回第一个错误 |
| U20 | Low    | **开启了鼠标捕获，但所有鼠标事件都被丢弃**                                                         | `tui.rs:22` `EnableMouseCapture`；`normal.rs:71` 等 `Event::Mouse(_) => None`                                                                                                                                                                                                                                                                                            | 用户失去终端原生的选择、复制和滚轮，却没有换来任何功能；`?1003h` 还让每次鼠标移动都唤醒事件循环                                                                                                                                                                                                                                                                                                                                                                                     | 实现鼠标处理之前不要开启，或做成 `mouse` 选项                                                                         |
| U21 | Low    | **颜色没有能力探测**                                                                               | `hl.rs:215-246` 把十六进制颜色一律解析成 `Color::Rgb`                                                                                                                                                                                                                                                                                                                    | 总是输出 24 位 SGR；没有 `COLORTERM` / terminfo 检测，没有 256 色回退，不支持 `NO_COLOR`（grep 无结果）。只影响配置了配色方案的用户                                                                                                                                                                                                                                                                                                                                                 | 检测 `COLORTERM`，回退到 256 色                                                                                       |

U15 / U16 是这一轮最值得先看的：它们不是崩溃，而是**在最普通的操作（空行上 `a` / `i`）里静默改坏文件**，release 下没有任何提示。

**值得保留**：

- 分层清晰：按键 → `Operation` → `cursor_ops` → viewport → canvas。`MockOperation` / `MockEventReader` 让上面这些复现都只需要 20 行左右。
- 视口模型处理了部分可见宽字符的首尾填充列，行为与 Vim 一致，文档也很完整。
- canvas 的格子模型（显式续接格 + RoaringBitmap 脏标记）是很好的基础，只差真正和 `prev_frame` 做比较。
- 事件循环用自身的 waker 批量处理输入，用脏标记控制重绘，鼠标和焦点事件不触发重绘，JS 通过 channel 解耦。
- 测试套件庞大且结果确定，随机化的视口测试也已经开始出现。

---

## 6. 工程质量

### 6.1 测试与 CI

- **原评审基线 `0634d45` 的测试是红的**：`cargo nextest run --workspace --no-fail-fast` → 722 个测试，709 通过，13 失败（分类见 §1.2：C1 ×7、错误文案漂移 ×2、`import.meta` ×2、`encodeInto` ×2）。而 CI 只在 `main` 的 push/PR 上触发（`.github/workflows/ci.yml:2-8`，`optional.yml` 同理），原评审时 `arch2` 比 `main` 领先 43 个提交，上面做了一次引擎替换这么大的改动，却没有任何自动化反馈。**建议对所有分支的 push 都跑一个轻量的 `cargo test`**，或者至少对 `arch*` 分支开启。在 `f1d8144` 上复跑同一套测试，结果仍为 **709 通过、13 失败**，其中 11 个在 `js/module/fs_loader_tests.rs`，2 个在 `js/binding/global/text_encoder_tests.rs`。
- **CI 覆盖面**（`ci.yml`）：`check`（bundle 新鲜度 `just bundle; git diff --exit-code HEAD`、`cargo-deny check advisories --allow unmaintained`、fmt、doc）、`clippy` 矩阵 `[stable, 1.90.0]`、`unit_test` 矩阵 `[ubuntu-22.04-arm, macos-15-intel, windows-11-arm]`（用的是**普通 `cargo test`**，而 `DEVELOPMENT.md` 和覆盖率 job 用的是 nextest；矩阵里没有 x86 Linux 和 Apple Silicon）、`coverage`（llvm-cov + nextest）、`build`（release 与 nightly profile × ubuntu/windows）。**没有 miri job**，尽管 `justfile` 有 miri 配方，而 C2 / `unsafe { set_len }` 正是 miri 能抓的类型。`nightly.yml` 每周一跑一次。`optional.yml` 里有 `crate-ci/typos`，所以本文档也要保持 typos 干净。
- **JS bundle 新鲜度没有问题**（第二轮实测）：在 `0634d45` 按 bundle 配方重新执行 `tsc + rollup + terser`，7 个 `rsvim_core/js/*.min.js` 与已提交版本逐字节一致。当时最近一次 `src/` / `types/` 改动是 `ea04df2`（2026-11-23），`cargo +nightly fmt --check` 也通过。当前配方位于 `justfile:181-186`。原评审发现的三个 rustdoc 错误涉及核心模块、`Rsvim::close_trackers` 和 `text_encoder` 的文档链接。在 `f1d8144` 上复跑 `RUSTDOCFLAGS=-Dwarnings cargo doc --workspace --no-deps` 已通过。
- **测试与生产分叉**：`FsResolver::resolve` 的 `cfg(test)` 版本（`js/module/fs_loader.rs:115-124`）会重建 resolver，`js/module/fs_loader_tests.rs` 的直接 resolve 测试绕过 QuickJS。建议增加通过 `JsRuntime::execute_module` 覆盖解析的测试。
- **测试体量失衡**：`viewport_tests.rs` 22.6k 行、`insert_tests.rs` 14.3k 行、`normal_tests.rs` 8.1k 行，大多是手写的期望网格。建议引入 snapshot（`insta`）或者表驱动的生成，降低维护成本。
- 好的方面：`TestJs`（`tests/js.rs:60-160`）把事件循环缩成可测的版本，probe 测试几乎都能直接在它上面写。需要走编辑器生命周期的测试使用 `Rsvim::run_mock_events` 或 `Rsvim::run_mock_operations`（`evloop.rs:879-893`）。`MockEvent::Exit` 和 `MockOperation::Exit` 都令输入流结束，由 `handle_input`（`:1021-1036`）触发退出。

### 6.2 构建

- **`rsvim_cli/build.rs` 把整个 `rsvim_core` 作为 build-dependency**（`rsvim_cli/Cargo.toml` 的 `[build-dependencies] rsvim_core`），只是为了在构建期调用 `quickjs_version()`。结果 QuickJS C、tree-sitter、icu、gix 等**为 host 再编译一遍**，构建时间几乎翻倍，交叉编译时还要为 host 准备 C 工具链。建议改成在运行时 `-V` 时调用 `rsvim_core::js::quickjs_version()`，或者在 build.rs 里从 `Cargo.lock` 读取 `rquickjs-sys` 的版本（`toml` 本来就是 build-dep）。[Medium]
- **MSRV 不一致，且合并会让 CI 变红**：`arch2` 的 `Cargo.toml:15` 是 `rust-version = "1.95.0"`，而 `main` 上是 `1.90.0`；`justfile:8` 的 `msrv := "1.90.0"`（`build-msrv` / `clippy-msrv` / `test-msrv`，`justfile:55-107`）、`DEVELOPMENT.md:30-34`（`+1.90`）、`ci.yml` 的 clippy 矩阵（`1.90.0`）都还是 1.90。cargo 看到 `rust-version` 高于工具链会直接拒绝构建，所以 **`arch2` 合入 `main` 后 1.90 的 clippy job 必红**（本机工具链是 1.100.0，所以本地发现不了）。要么把四处一起改成 1.95，要么把 `Cargo.toml` 改回 1.90 并确认确实能编译。[Medium]
- **profile 与诊断**（`Cargo.toml:115-127`）：`[profile.release]` 是 `panic = "abort"` + `opt-level = "s"` + `lto` + `strip = true`；`[profile.nightly]` 打开 `debug` 和 `debug-assertions`、`panic = "unwind"`。这意味着 release 下**任何后台线程的 panic（C2、J1）都会直接终止整个编辑器**，唯一的诊断是 panic hook 写的 coredump 文件（而它又丢了 panic 消息，H5）；`strip = true` 还让 dump 里没有符号。`log` crate 设置了 `max_level_trace` + `release_max_level_error`，release 下 trace/debug 日志是编译期删除的，线上问题没法靠日志定位。
- **V8 残留**：`justfile:10-13` 关于 V8 静态库和 CRT 的说明，`rollup.config.js:6,13` 中的 "v8 module"，`js/module/fs_loader.rs:26` 的 "using v8’s built in objects"，以及 `js/binding.rs:48-49,83-84,104-106` 的旧实现引用。[Low]
- **内置 JS 很小**（7 个 `.min.js` 一共约 20KB），每次启动从源码编译的成本可以忽略。目前**不需要**照搬 LLRT 的字节码缓存（`llrt_core/build.rs`）。调研 `js-engine.md` §11.8 也提醒过，QuickJS 字节码必须来自可信来源。

### 6.3 依赖

- **`geo`** 只被用来定义 `Coord/Point/Rect` 三个类型别名（`coord.rs:46-55`），却带来了约 41 个传递依赖（`rsvim_core` 一共约 285 个）。建议自己定义这三个小结构体。[Medium]
- **`icu` + `compiled_data`** 用于 EastAsianWidth 和分词，体积很大，但确有必要。可以评估 `unicode-segmentation` 或 `unicode-width` 是否足够（`unicode-width` 已经在 workspace 依赖里了）。[Low]
- **依赖使用情况扫描**（第二轮，`rg` 逐个 crate 核对）：`geo` 只用于 `coord.rs:46-55` 的三个别名（及 `:62,69` 的 `CoordNum` 约束）；`heck` 只被 `rsvim_macro/src/js.rs:1`（死代码，见 §6.5）使用；`gix` 只在 `rsvim_cli/build.rs:33` 取 git commit；`junction` 只在 `fs/internal.rs:574`（Windows symlink）；`normpath` 只在 `util/paths.rs:30`；`smallvec` 只在 `ui/viewport/draw.rs:16`；`num-traits` 只在 `ui/tree/internal/shapes.rs:27`（只用了 clamp）；`litemap`、`roaring`、`lru`、`arcstr` 各只有 1~2 处使用。`unicode-width` 只是 dev-dependency，而生产代码用的是 `icu`（`buf/unicode.rs:6-9`，`compiled_data` 会带上大块数据表）。tokio 的 `signal` feature 没有任何代码使用（H5：没有信号处理）。`strum` 没有直接的 `strum::` 引用，但 derive 代码需要它，**不要**当作未使用依赖删除。小依赖多半值得保留，值得换的是 `geo`、`gix`（build）、`icu` 的数据表。
- `lock!` 宏就是 `.lock().unwrap()`（`util/lock.rs`）：任何持锁线程 panic（unwind 配置下）都会让 mutex 中毒，之后每次加锁都会 panic。可以考虑换成 `parking_lot::Mutex`（不会中毒），或者在宏里用 `unwrap_or_else(PoisonError::into_inner)`。[Low]

### 6.4 文档与实现不一致

| 文档                                                                             | 说法                                                                                                                                                                                                                                                              | 实际                                                                                                                                                                                                |
| -------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| RFC `0-Principles.md`、`3-JavaScriptRuntime.md`                                  | "powerful V8 js engine"                                                                                                                                                                                                                                           | 已经换成 QuickJS-ng，需要更新动机部分（体积、启动速度、可嵌入性），并说明放弃 JIT 的代价                                                                                                            |
| RFC `2-EventLoop.md` 伪代码                                                      | V8 isolate 和绑定状态、"Js wake-up `Notify`"、"Bounded backoff timer (1ms → 16ms)"、"spin budget"、"Report … stalled TLA"                                                                                                                                       | 现在由 QuickJS-ng 执行 JavaScript，绑定通过 `state(&ctx)` 访问 `JsState`。事件循环是 settle → paint → select（`evloop.rs:919-1018`），更简单也更好，但 RFC 需要重写                                                                                              |
| 原 `js/runtime.rs:52-55`                                                            | "`evloop-plan-v2.md`"、"`evloop-quickjs-plan-claude.md` §8.6"                                                                                                                                                                                                     | 原注释已随 `5cb62f5` 的 runtime 合并移除                                                                                                                                                                      |
| `investigation/js-runtime-modules.md` §11（`:3099-3105`）                        | "Mapping to rsvim"：把 rsvim 当作 V8 embedder，写明 "No rsvim checkout was available … source was not checked"，并列出 V8 时代的 `ModuleMap{main, by_path: FoldMap<ModulePath, v8::Global<v8::Module>>, by_id}`（`js/module/module_map.rs`，已在 `faea828` 删除） | 整节过时（而且从未对照过源码）。arch2 上 QuickJS 自己拥有模块图，rsvim 没有 `ModuleMap`，由 `js/module/{core_loader,fs_loader}.rs` 实现 rquickjs 的 `Resolver` 和 `Loader`；应补一节 "rsvim on QuickJS"，内容可以直接取自本文 §4.3 |
| `investigation/js-engine.md:135,716,819`                                         | 列出 embedder 需要提供的 `import.meta` host 回调                                                                                                                                                                                                                  | rsvim 目前没有实现（H12），调研的这条"待办"可以直接回链到这里                                                                                                                                       |
| RFC `0-Principles.md:20`、`2-EventLoop.md:56`、`3-JavaScriptRuntime.md:36,40,50` | 多处把 "V8 js engine" 写成引擎（"the V8 js engine stops running and gives the main thread to the editor"）                                                                                                                                                        | 同第一行，需要全文替换并重写动机；`rfc` 自 `d0d3e7a`（2026-10-27）之后没有更新                                                                                                                      |
| `js.rs:95` 对 `quickjs_version()` 的文档                                         | 示例 "(e.g. `2024-01-13`)"                                                                                                                                                                                                                                        | 过时的示例版本（见 E9）                                                                                                                                                                             |
| 原 `js/core_modules.rs:19-22` | 文档链接指向 `crate::js::loader::core_loader::CoreModuleLoader` | `ca48107` 合并后，`js/module/core_loader.rs:23-25` 链接到同文件的 `CoreLoader`。 |

### 6.5 死代码 / 清理

`rsvim_macro` 中的 `ToV8`/`FromV8` derive（`rsvim_macro/src/lib.rs:25-180`）和 `rsvim_macro/src/js.rs`，QuickJS 迁移后已经没有任何使用者，但 `binding/{syn,cmd,process}.rs`、`js/command.rs` 的注释里仍然到处是 "the v8 backend does …"，这些注释描述的是已经不存在的代码，应该删除或改写；`IncrementalId::next` 到 `MAX` 时回绕到起始值（`lib.rs:296-310`），对 i32 的 `TimerId`/`ResourceId` 来说，理论上可能和仍然存活的旧 id 冲突（实际不太可能触发，但值得加个注释）。`resource.rs:76-81` 被注释掉的类型、`cursor_ops.rs` 里被注释掉的旧实现仍在。原 `js/import_map.rs` 已在 `4071ab7` 删除，自定义 `ModuleLoader` 及旧 `FsModuleLoader` 已在 `d27f232` 移除，`EventLoop` 别名已在 `5644aa0` 删除。另外第一轮评审时仓库根目录有 9 个 `rsvim_coredump_*.log` 和 2 个 `rsvim_*.log`（被 `.gitignore` 的 `*.log` 忽略，本轮复核时已被清理），说明崩溃文件落盘的位置有问题（H5）。

### 6.6 `DEVELOPMENT.md` "Principles / Rust" 规范符合度（第二轮新增）

`0634d45` 在 `DEVELOPMENT.md:58-65` 新增了三条 Rust 规范：(1) 永远用 `xxx.rs`，不用 `xxx/mod.rs`；(2) 单元测试放在 `xxx.rs` 旁边的 `xxx_tests.rs`；(3) `#[cfg(test)] mod xxx_tests;` 紧跟在 `pub mod xxx` / `mod xxx` 后面，中间隔一行。对 `rsvim_core/src`、`rsvim_cli/src`、`rsvim_macro/src` 做了完整扫描（`rsvim_cli`、`rsvim_macro` 没有任何 `cfg(test)` 文件，全部合规）：


下表保留 `0634d45` 上的规范核对记录。`command/mod.rs` 和 `command/tests.rs` 已迁到 `js/command.rs` 和 `js/command_tests.rs`；`runtime.rs`、`host.rs` 已合到 `js.rs`，相应测试在 `js_tests.rs`；`module_map_tests.rs` 和原 `fs_loader_tests.rs` 合到了 `js/module/fs_loader_tests.rs`，微任务测试并入了 `js/binding/global_tests.rs`。当前 `DEVELOPMENT.md:61-71` 已明确声明和导入在第一段，测试模块集中在第二段。
| 规则                                     | 违规位置                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | 建议                                                                                                                                                                                                                                                                                                                                                                                                             |
| ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| (1) 不用 `mod.rs`                        | `rsvim_core/src/js/command/mod.rs`（323 行；同目录有 `attr.rs`、`attr_tests.rs`、`ctx.rs`、`def.rs`、`opt.rs`、`opt_tests.rs`、`tests.rs`）。**这是全仓库唯一的 `mod.rs`**                                                                                                                                                                                                                                                                                                          | 改成 `js/command.rs` + `js/command/` 子目录                                                                                                                                                                                                                                                                                                                                                                      |
| (2) 测试文件命名                         | `rsvim_core/src/js/command/tests.rs`（387 行）不叫 `*_tests.rs`，应是 `command_tests.rs`（随上一条一起改为 `js/command_tests.rs`）。`rsvim_core/src/tests.rs` 与 `tests/**` 是测试辅助模块（`lib.rs:35-36` 的 `#[cfg(test)] pub mod tests;`），不是单元测试文件，建议在规则里写明这个例外                                                                                                                                                                                           | 重命名；规则补一句例外                                                                                                                                                                                                                                                                                                                                                                                           |
| (2) 内联测试模块                         | `rsvim_core/src/js/runtime.rs:101-201` 是内联的 `pub mod tests { … }`（声明在 `:102`）                                                                                                                                                                                                                                                                                                                                                                                              | 移到 `runtime_tests.rs`                                                                                                                                                                                                                                                                                                                                                                                          |
| (2) 没有同名源文件的 `_tests.rs`（孤儿） | `rsvim_core/src/js/module_map_tests.rs`（`js.rs:86-87` 声明，**没有 `js/module_map.rs`**，V8 时代 `ModuleMap` 的遗留，13 个失败测试里有 11 个在这里）；`rsvim_core/src/js/binding/global/microtask_tests.rs`（`binding/global.rs:20-21` 声明，微任务代码就在 `binding/global.rs` 本身）                                                                                                                                                                                             | `module_map_tests.rs` 按测试内容拆到 `fs_loader_tests.rs` / `host_tests.rs`（import.meta 相关放到 loader 侧），顺便修 C1 / H12；`microtask_tests.rs` 并入 `global_tests.rs`                                                                                                                                                                                                                                      |
| 死文件                                   | `rsvim_core/src/js/import_map.rs` 没有被任何 `mod` 声明，从不编译                                                                                                                                                                                                                                                                                                                                                                                                                   | 删除                                                                                                                                                                                                                                                                                                                                                                                                             |
| (3) 声明位置                             | 按字面要求（紧跟自己的 `mod xxx;` + 一个空行）有 **52 处**不合规，文件有：`lib.rs:22-34`、`js.rs:58-64` 与 `:83-87`（被 `quickjs_version()` 隔成两组，`:66-80`）、`buf.rs:9-15`、`state.rs:18`、`ui.rs:9-11`、`buf/text.rs:7-9`、`buf/opt.rs:7-9`、`js/binding.rs:20-38`、`js/command/mod.rs:9-11`、`js/binding/global.rs:21-23`、`ui/canvas.rs:7`、`ui/tree/internal.rs:9-15`、`ui/widget/cmdline.rs:8`、`ui/widget/window.rs:7-9`、`ui/canvas/frame.rs:7-9`、`state/fsm.rs:14-18` | 全部是同一种形态：整个仓库的现状是"在所有 `pub mod` 之后集中放一块 `#[cfg(test)] mod x_tests;`"（如 `buf.rs:3-15`、`state/fsm.rs:3-18`，`lib.rs` 还有 `// Only for unit test.` 注释）。**这是规则文字与仓库惯例之间的分歧，不是 52 个 bug**：要么把规则改成"集中放在 `mod` 块之后"，要么用脚本逐个挪到各自的 `mod` 下面。建议先定哪一种，再用 rustfmt 之外的 lint 脚本固化，否则以后每个新模块都会被这条规则卡住 |

规则本身没有 CI 检查；建议加一个 10 行的脚本（`find -name mod.rs`、`rg "^\s*(pub )?mod tests \{"`、检查每个 `*_tests.rs` 有同名的源文件）放进 `just check`，这样 `arch2` 合入前就不会再长出新的违规。

---

## 7. 建议路线图

**P0：本周内，都是小改动**

1. C1 + H12：`maybe_parent(base)`；在 `impl Loader for FsLoader` 里填充 `import.meta`；改两个仍断言 V8 文案的测试；让 `js/module/fs_loader_tests.rs` 的失败用例通过。
2. C2 / C4：JS 可达路径和启动路径上的 `unwrap` / `unreachable!` 改成返回错误；打开失败时回退到空 buffer。
3. C3：进入 cmdline 模式后刷新输入框视口，光标代码容忍空视口，启动时校验终端尺寸（§5.2 U1）。
4. H10：续接格输出空串，并加 shader 列宽测试（§5.2 U2）。
5. H5：panic hook 改用 Display 并把文件写到 cache 目录；加 `TerminalGuard`。
6. CI：让 `arch2` 也跑 `cargo test`；统一 MSRV（1.90 / 1.95，§6.2）——否则 `arch2` 合入 `main` 时 clippy 1.90 job 必红。
7. U15 / U16：`cursor_ops.rs:110-113,131-134` 的 `None` 分支返回 0，补 LF / CRLF 空行单测。
8. J1：`fs.ts` 四个读写方法先断言 `#rid` 非空；同时把 `rid: Coerced<i32>` 改成严格类型。

**P1：下一个里程碑**

1. H1 / H6：JSON 转义、条件导出、resolver 错误透出。
2. H2：binding 改为接收 TypedArray 视图；`encodeInto` 按规范实现。
3. H3：子进程改用 `tokio::process`，完成后自动释放资源，退出时发信号终止。
4. H7：退出排空模式（有上限）。
5. M8：收起 `__InternalRsvimGlobalObject`。
   5a. J2 / J3 / J5：`mkdir_a` 补 mode；d.ts 改成 `name` / `code`；`stdin` 要么可写要么 spawn 后立即关闭；J4：dispose 幂等；M9：`nargs` / `bang` 要么实现要么从文档里删。
6. H11 / U4 / U5：实现 resize；diff 渲染真正和 `prev_frame` 比较，并使用同步输出；按键匹配检查修饰键，加一个不依赖 JS 的紧急退出路径。

**P2：持续改进**

- 更新 RFC 0/2/3，删除过时文档引用；清理剩余死代码和 V8 残留；给 `DEVELOPMENT.md` 的当前 Rust 规范补检查脚本（§6.6）。
- 补 `--clean` / `-u` 命令行选项（配置出错时的逃生口）；U17 curswant、U18 逻辑行数、U20 鼠标、U21 颜色探测。
- 改掉 build-dep 上的 `rsvim_core`，换掉 `geo`。
- 错误对象带上 `code`；补齐 `console` / `AbortController` / `URL` 等常用全局。
- 测试 snapshot 化。

**Deferred**

- H4. Revisit how users can interrupt runaway JavaScript.

---

## 8. JavaScript native resource lifetime review

This follow-up reviews `4071ab7` and builds on findings C2 and H3 above. `ResourceTable` strongly owns Rust resources, while JavaScript wrappers hold numeric IDs. QuickJS can collect a wrapper without releasing its table entry. Explicit disposal gives callers a predictable release point, and native object finalization can reclaim resources when callers omit it. [ResourceTable](rsvim_core/src/js/resource.rs#L72)

### Findings

1. **P1 · Child and pipe handles survive successful `wait()`.** Rust waits and returns an exit status without removing the child entry. JavaScript clears its ID after `wait()` succeeds, and `await using` follows the same path. The stdout and stderr entries also remain after `text()` reads to EOF. On Unix, a child that exits without anyone waiting for it can remain a zombie. [Child wait](rsvim_core/src/js/binding/process_async.rs#L41) · [Pipe reads](rsvim_core/src/js/binding/process_async.rs#L99) · [JavaScript disposal](src/process.ts#L233)
2. **P1 · Pipe ownership can stall both `wait()` and editor shutdown.** Spawn removes the piped stdin handle from `Child` and stores it separately. The JavaScript API offers no way to write to or close that handle, so a child waiting for stdin EOF can stall indefinitely. Stdout and stderr default to pipes, and an unread pipe can fill and block the child. The editor waits for outstanding `Blocked` operations during shutdown, including a requested child wait. [Spawn and pipe registration](rsvim_core/src/js/binding/process/command.rs#L103) · [JavaScript child handles](src/process.ts#L171) · [Wait classification](rsvim_core/src/js/binding/process_async.rs#L33) · [Editor shutdown](rsvim_core/src/evloop.rs#L838)
3. **P1 · `close()` races with already submitted file I/O.** The worker looks up the file ID after submission. If `close()` removes the entry first, the worker panics. If the worker acquires its `Arc` first, the operation can finish. In an unwinding build, the operation layer turns the worker panic into a rejected promise. The release profile aborts the process. Acquire the file reference at submission time before adding automatic cleanup. [Read and write submission](rsvim_core/src/js/binding/fs_async.rs#L90) · [Worker lookup](rsvim_core/src/js/binding/fs/internal.rs#L302) · [Blocking operation wrapper](rsvim_core/src/js/ops.rs#L253) · [Release profile](Cargo.toml#L126)
4. **P2 · Abandoned directory iterators and streaming decoders leave entries behind.** `readDir()` and `readDirSync()` close the directory on exhaustion or iterator return. Dropping a generator after a manual `.next()` does not run its `finally`. A `TextDecoder` discarded after `{ stream: true }` leaves its decoder in the table because the current cleanup runs on a subsequent non-streaming `decode()`. [Directory iteration](src/fs.ts#L177) · [Streaming decode cleanup](src/00__web.ts#L268)

### Recommended ownership model

- **Files and directory iterators.** Replace the numeric ID with a private `rquickjs::Class` handle. A file handle can own an `Option<Arc<Mutex<File>>>`. `close()` and `using` release the object's reference, and each asynchronous operation clones the `Arc` before submission. Already submitted I/O can finish, new I/O on a closed handle returns a JavaScript error, and the last Rust owner closes the descriptor. An asynchronous open completion should carry the owned Rust file until the JavaScript thread constructs the native object, so dropping the completion also closes the file. Apply the same ownership model to `ReadDir`. [Current file binding](rsvim_core/src/js/binding/fs_async.rs#L64) · [Operation completion](rsvim_core/src/js.rs#L392) · [rquickjs native finalizer](https://docs.rs/crate/rquickjs-core/0.14.0/source/src/class/ffi.rs)
- **Streaming decoders.** Let a native object own `encoding_rs::Decoder` directly. The binding runs on the JavaScript thread and needs no shared table or locking for the decoder. A final non-streaming decode can release the streaming state immediately. [Decoder binding](rsvim_core/src/js/binding/global/text_encoder.rs#L142)
- **Child processes.** Start a Tokio task at spawn time that owns `tokio::process::Child`, waits for exit, and caches the outcome for JavaScript `wait()`. Give each pipe its own native owner so a retained `stdout` can outlive the JavaScript child wrapper. Close piped stdin when it has no writer and provide a way to consume both output pipes concurrently when callers need complete output. Use an explicit policy for terminating or detaching children. Add any required cleanup to the normal editor shutdown path because the CLI ends with `std::process::exit()`. [Child wrapper](src/process.ts#L155) · [Shutdown flow](rsvim_core/src/evloop.rs#L914) · [CLI exit](rsvim_cli/src/bin/rsvim.rs#L81)
- **`FinalizationRegistry` as a migration step.** This can reuse the existing ID interface. Explicit close and GC callbacks should share an idempotent release path. QuickJS queues registry callbacks as jobs and skips enqueueing during runtime destruction. Native classes release Rust ownership directly when QuickJS destroys the object. [QuickJS registry implementation](https://docs.rs/crate/rquickjs-sys/0.14.0/source/quickjs/quickjs.c) · [rquickjs native finalizer](https://docs.rs/crate/rquickjs-core/0.14.0/source/src/class/ffi.rs)

### Verification

A standalone probe used the repository's pinned `rquickjs 0.14.0` and feature set. With a reachable JavaScript cycle, `run_gc()` kept the native file owner alive. After the cycle became unreachable, `run_gc()` released that owner. A separate `Arc` representing in-flight I/O kept the file usable until it released the last reference. The findings above come from source review at `4071ab7`. Repository integration tests were not run for this follow-up. [Dependency configuration](Cargo.toml#L99) · [Pinned version](Cargo.lock#L3260)

---

## 9. Editor ownership proposal

Source review at `f19a8ed` on `arch2`. The stages below describe proposed changes and how to validate them.

### 9.1 Current ownership

`Evloop`, `JsRuntime`, and `JsState` each hold a clone of `Editor`. A clone copies `CliOptions` and shares seven fields through `Arc<Mutex<_>>`. Terminal input, rendering, and synchronous JavaScript bindings access editor state on the event-loop thread. The background paths that reach into these seven fields are syntax parsing, asynchronous grammar registration, and file and process resource operations. [Editor fields](rsvim_core/src/evloop.rs#L63) · [Loop construction](rsvim_core/src/evloop.rs#L351) · [JS runtime construction](rsvim_core/src/js.rs#L272)

| Field | Current access | Proposed ownership |
| --- | --- | --- |
| `cli_opts` | Startup reads the input paths. | Store the options as a value in the shared editor. |
| `tree` | The FSM, rendering, and JS bindings access it on the editor thread. | Keep the existing handle for the first stage. Move to event-scoped and frame-scoped borrows in the UI stage. |
| `buffer_manager` | The editor opens and edits buffers. A parse worker looks up a buffer and writes its syntax result. | Store it in `Editor` as `RefCell<BufferManager>`. Apply parser results on the editor thread. |
| `cmdline_text` | The FSM and JS write command-line text and messages. Widgets render it through weak references. | Keep the existing handle for the first stage. Pass text through the input and render contexts in the UI stage. |
| `syntax_manager` | The editor and JS read the registry. Asynchronous loading inserts grammars from a Tokio task. | Store the registry in `Editor` as `RefCell<SyntaxManager>`. Share only the loader with the loading task. |
| `colorscheme_manager` | Buffer creation and widget drawing read the active scheme. | Store it directly in `Editor` and borrow it for buffer creation and drawing. |
| `command_manager` | JS registers commands and the event loop resolves Ex requests on the same thread. | Let `JsState` own a plain `CommandManager`. |
| `resource_table` | JS and background file and process operations look up or create resources. | Move the shared table to `JsState` and retain its synchronization until resource lookup and close semantics can be changed together. |

### 9.2 Editor-thread ownership and background results

Share a single `Rc<Editor>` between `Evloop` and `JsState`. Let `JsRuntime` access the editor through its state. Use separate `RefCell` fields for the two registries so a buffer lookup and a syntax lookup can borrow independently. Keep those borrows within one synchronous operation. Release them before yielding or calling JavaScript that can re-enter a binding. [JS context state](rsvim_core/src/js.rs#L125) · [JavaScript entry](rsvim_core/src/js.rs#L338)

After the first stage, two of the original seven `Arc<Mutex<_>>` fields remain in `Editor`, for the tree and command-line text. Four wrappers disappear on the buffer, syntax, color scheme, and command managers. The resource table's wrapper moves to `JsState`. The parser and loader may keep their narrower synchronization while workers still use them. [Parser state](rsvim_core/src/syntax.rs#L128) · [Syntax loader](rsvim_core/src/syntax.rs#L276)

**Command registration and execution**

Move `CommandManager` into the existing `JsState` borrow boundary. Parse an Ex request into an owned command while borrowing the registry, then release that borrow before entering QuickJS. Apply the same rule when returning a command definition to JS. Retrieve or update the definition first, then build the JS object after releasing the registry borrow. Preserve explicit cleanup of registered `Persistent` callbacks in `JsRuntime::drop`, while the QuickJS runtime is alive. [Ex request handling](rsvim_core/src/evloop.rs#L272) · [Command bindings](rsvim_core/src/js/binding/cmd.rs#L99) · [Runtime cleanup](rsvim_core/src/js.rs#L501)

**Incremental syntax parsing**

1. The event loop takes the pending edits and the current parser inputs for a buffer, then marks that syntax instance as parsing. Keep at most one parse in flight per syntax instance. The worker receives the parser inputs and a sender. [Parse request](rsvim_core/src/evloop.rs#L653)
2. Send the tree, parsed editing version, and highlight captures back in `SyntaxEditResp` together with `BufferId` and `SyntaxId`. The event loop performs the lookup and applies the result. Discard results for a removed buffer or a replaced syntax instance. [Response message](rsvim_core/src/chan/master.rs#L36) · [Master message handling](rsvim_core/src/evloop.rs#L633)
3. For the same syntax instance, install the parsed version even if more edits have arrived. The returned tree serves as the base for the next incremental batch. Clear the parsing flag, schedule any accumulated edits, and let the existing dirty flag drive repainting. [Pending syntax edits](rsvim_core/src/syntax.rs#L239) · [Event application](rsvim_core/src/evloop.rs#L252)

The worker no longer needs a reference to the live buffer or its manager once it has the inputs. Moving the parser itself into the worker and returning it with the result could remove another lock later. That change would also need to define how parser ownership is recovered on failure. [Worker capture](rsvim_core/src/evloop.rs#L696)

**Grammar loading and buffer creation**

- Have asynchronous `loadParser` send the loading request and a `SyntaxLoader` handle to the worker. Return the grammar and metadata through the existing operation completion. Register them in the completion callback, release the registry borrow, then resolve the Promise with the names. When `await loadParser()` returns, the registry must already answer lookups for the new grammar. A failed load rejects through the existing operation path. [Asynchronous binding](rsvim_core/src/js/binding/syn.rs#L146) · [Loader result](rsvim_core/src/syntax.rs#L552) · [Promise settlement](rsvim_core/src/js.rs#L391)
- Keep the synchronous API available for configuration that needs to register a grammar before the initial buffers open. Asynchronous results become visible when the event loop handles the completion. [Synchronous binding](rsvim_core/src/js/binding/syn.rs#L132) · [Startup order](rsvim_core/src/evloop.rs#L418)
- Pass borrowed `SyntaxManager` and `ColorSchemeManager` to buffer creation where needed, removing the manager-level weak references. Give the draw context a borrowed color scheme manager and drop its unused syntax manager field. Buffers can continue sharing immutable color scheme values independently of the registry. [Buffer manager](rsvim_core/src/buf.rs#L209) · [Buffer color scheme](rsvim_core/src/buf.rs#L64) · [Widget context](rsvim_core/src/ui/widget.rs#L15)

### 9.3 UI borrows and resource lifetimes

For UI state, change `StateContext` to borrow the data it needs for one input event and pass mutable references only to handlers that write. Drop the unused buffer-manager handle from the current FSM context. Supply command-line text through `WidgetContext` during drawing so its widgets no longer store a weak pointer to it. Window widgets also hold a weak buffer handle. If individual buffer locks are worth removing afterward, use `BufferId` for window-to-buffer links and resolve it through the buffer manager when editing or drawing. That change needs to account for a window whose buffer is removed. [Input dispatch](rsvim_core/src/evloop.rs#L579) · [FSM context](rsvim_core/src/state.rs#L36) · [Command-line widget](rsvim_core/src/ui/widget/cmdline/input.rs#L13) · [Window buffer link](rsvim_core/src/ui/widget/window.rs#L21)

Move `ResourceTable` ownership beside the JS bindings, with its current shared handle. To remove the table-level lock in a later change, resolve a resource ID on the editor thread at submission time and give the worker only the handle for that file, iterator, or process. Return newly opened resources in the completion and register them before resolving their Promises. Define how `close()` interacts with a submitted operation before changing that ordering. A per-resource lock can still serialize access to a shared file cursor or iterator. See [section 8](#8-javascript-native-resource-lifetime-review) for the corresponding native handle and disposal proposal. [Async filesystem bindings](rsvim_core/src/js/binding/fs_async.rs#L64) · [Process wait](rsvim_core/src/js/binding/process_async.rs#L23) · [Resource container](rsvim_core/src/js/resource.rs#L15)

### 9.4 Implementation order and verification

1. Move the command registry into `JsState`. Exercise registration, replacement, removal, and execution, including a callback that changes the registry. Verify runtime shutdown with registered commands.
2. Transfer parse results through `SyntaxEditResp`, move grammar insertion to the JS completion callback, and then narrow the ownership of the two registries. Exercise edits arriving during a parse, a stale result after buffer removal or syntax replacement, successful and failed grammar loading, and a registry lookup immediately after `await loadParser()`.
3. Replace the color scheme manager's shared handle with borrows and move the resource table into `JsState`. Check startup buffer creation, command-line drawing and early `cmd.echo()`, file operations, and shutdown with an in-flight write. Preserve the existing tracker behavior during this move. [Tracker shutdown](rsvim_core/src/evloop.rs#L742)
4. Convert the FSM and render contexts in a separate UI change. Exercise mode switches, command-line input and messages, and rendering after edits. Treat any resource close-ordering change as a separate change with explicit cases for operations submitted before and after close.

Use `just clippy` and the relevant `just test` filters for each change. Run the full suite after the first stage and after the UI changes. For the parse-result handoff, control the ordering of request, edit or replacement, and completion in the regression tests so their outcome does not depend on worker speed. [Development commands](DEVELOPMENT.md#commands)

---

## 10. Tree-sitter syntax and highlight lazy loading

Reviewed at `8d48fe0` on `arch2`, using Tree-sitter and `tree-sitter-loader`
0.27.1 and rquickjs 0.14.0. Rsvim removed support for JavaScript dynamic
`import()` during the V8-to-QuickJS migration. The proposed configuration uses a
static import of `rsvim:syn`. Rust loads the grammar and queries when a buffer
first needs them. [Pinned dependencies](Cargo.lock#L3260) · [Tree-sitter version](Cargo.lock#L3907) · [QuickJS module setup](rsvim_core/src/js.rs#L255)

### 10.1 Current path and findings

Startup evaluates `rsvim.js`, creates the CLI buffers and opens a window on the
first buffer. Each named buffer looks up its extension in `SyntaxManager` during
creation. If a grammar is already loaded, the buffer creates a `Syntax`, and
`Evloop` queues an initial `SyntaxEdit::New`. A blocking worker parses and queries
the buffer. The viewport consumes the resulting captures and resolves them through
the color scheme. [Startup order](rsvim_core/src/evloop.rs#L418) · [File buffer construction](rsvim_core/src/buf.rs#L284) · [Initial syntax edit](rsvim_core/src/evloop.rs#L454) · [Viewport drawing](rsvim_core/src/ui/viewport/draw.rs#L153)

1. **P1 · Late parser registration leaves existing buffers without syntax.**
   The startup module can suspend at `await syn.loadParser()`, and buffer creation
   can run before the grammar enters the registry. The load completion inserts
   the grammar and returns its names. It leaves buffers created before insertion
   with `syntax == None`, and subsequent edits enqueue parsing only for buffers
   with a `Syntax`. The existing async binding test asserts the returned name
   with an empty CLI file list. The test registry also starts with fixture
   grammars, so a regression test needs a grammar absent from that registry.
   [Module evaluation](rsvim_core/src/js.rs#L360) · [Async registry insertion](rsvim_core/src/syntax.rs#L583) · [Edit scheduling](rsvim_core/src/state/fsm/insert.rs#L271) · [Binding test](rsvim_core/src/js/binding/syn_tests.rs#L8) · [Test registry](rsvim_core/src/syntax.rs#L778)
2. **P1 · A repository with multiple grammars can bind a file to the wrong parser.**
   Metadata preserves the path of each grammar, but both loading methods pass
   the repository's root `src` to the loader. Registration clones the one returned
   `Language` into every grammar entry. A repository with all parser sources in
   subdirectories fails to load. If a root parser is available, a different file
   type can receive that root parser and a query written for a different grammar.
   [Per-grammar path](rsvim_core/src/syntax.rs#L369) · [Repository source path](rsvim_core/src/syntax.rs#L437) · [Loading](rsvim_core/src/syntax.rs#L532) · [Registration](rsvim_core/src/syntax.rs#L810)
3. **P2 · Loading reads unused queries and recompiles the highlight query for each buffer.**
   Both loading methods read all configured highlights, tags, and injections
   query files. The current highlighter consumes only the highlights query, and
   `Syntax::new` compiles it on the buffer creation path. Opening several files
   of one language repeats compilation while the manager is locked. Query read
   and compile errors both become `None`, so a broken query can appear as a plain
   buffer without a diagnostic. The JavaScript metadata object exposes optional
   query text, which the explicit load APIs need to account for.
   [Query reads](rsvim_core/src/syntax.rs#L457) · [Query compilation](rsvim_core/src/syntax.rs#L166) · [Manager lookup](rsvim_core/src/buf.rs#L378) · [JS metadata](rsvim_core/src/js/binding/syn.rs#L43)
4. **P2 · Native parser loading blocks an async worker and serializes unrelated loads.**
   `async_load_grammar` awaits filesystem reads and then calls the synchronous
   native loader while holding one loader mutex. A cold load can run the C
   compiler under that lock. Other grammar loads and `syntaxParserLibPath` reads
   and writes also need it. The binding currently runs this future directly as a
   detached Tokio operation. [Async grammar loading](rsvim_core/src/syntax.rs#L552) · [Async binding](rsvim_core/src/js/binding/syn.rs#L146) · [Parser path](rsvim_core/src/js/binding/opt.rs#L234)

### 10.2 Reproduction and verification

Built and ran the Linux x86-64 debug CLI at `8d48fe0` in an 80-column by 8-row PTY.
Each run used a temporary working directory, a separate parser cache, and a
temporary `XDG_CONFIG_HOME` with `rsvim/rsvim.js`. With `RSVIM_LOG=trace`, the
checks used the buffer creation, registry lookup, capture, and parse completion
events from the editor log.

For the startup case, open `sample.c` containing `int main(void) { return 0; }`.
Point `grammarPath` at the absolute path of the checked-in `tree-sitter-c`
fixture and `syntaxParserLibPath` at a fresh directory for each run. Run
`target/debug/rsvim sample.c` from the temporary working directory. For the
synchronous control, replace the `await syn.loadParser(options)` expression
with `syn.loadParserSync(options)`. Both runs exit successfully. [C fixture](tests_and_benchmarks/tree-sitter-c/tree-sitter.json)

```javascript
import cmd from "rsvim:cmd";
import opt from "rsvim:opt";
import process from "rsvim:process";
import syn from "rsvim:syn";

opt.syntaxParserLibPath = "/absolute/path/to/empty-parser-cache";
const options = {
  grammarPath: "/absolute/path/to/tests_and_benchmarks/tree-sitter-c",
};
const names = await syn.loadParser(options);
cmd.echo(JSON.stringify([names, syn.listParsers()]));
setTimeout(() => process.exit(0), 750);
```

| Startup config | Observed order | Capture count |
| --- | --- | ---: |
| `syn.loadParserSync(...)` | Registry contains `c`, then `sample.c` is created and `SyntaxEditResp` arrives. | 7 |
| `await syn.loadParser(...)` | `sample.c` is created, then the registry contains `c`. No `SyntaxEditResp` arrives for that buffer. | 0 |

For the multi-grammar case, combine the C and Python fixture entries into one
`tree-sitter.json`. Put the fixtures in `c/` and `python/`, set each entry's `path`
to its subdirectory, and prefix the query paths accordingly. Use
`syn.loadParserSync` and open `sample.py` containing `def answer():` followed by
an indented `return 42`. With only the two subdirectories, the load rejects.
With the root `src` pointing to `c/src`, the API returns both names and the trace
records `file type:Some("py") grammar:Some("c")`. The Python buffer produces zero
captures. [Python fixture](tests_and_benchmarks/tree-sitter-python/tree-sitter.json)

`just build --locked --offline -p rsvim` succeeded. The 25 cases selected by
`RSVIM_LOG=error just test --locked --offline -p rsvim_core syntax_tests js::binding::syn_tests`
all passed. The PTY runs establish the attachment and grammar selection behavior.
Startup latency, time to first highlight, and memory use were outside this
verification.

### 10.3 Recommended loading model

**Register metadata during configuration.** Add a registration API such as
`syn.registerParser({ grammarPath })`. It reads `tree-sitter.json` and indexes the
grammar entries by file type and grammar name. Each entry resolves its own
`path/src` for native code and the manifest's paths for queries. Keep the explicit
`loadParser` and `loadParserSync` operations available for preloading. Preserve
the meaning of `listParsers()` as the set of loaded parsers and the optional query
text fields in `getParserMetadata()`. For an automatically loaded parser, query
texts outside the highlighting path can be filled on explicit metadata access.
[Public API](src/syn.ts#L33) · [Grammar metadata fields](src/syn.ts#L162)

**Trigger a load when a buffer first becomes visible.** Resolve the grammar on
the editor thread, paint the buffer with base colors while it loads, and submit
one blocking job per selected grammar and configuration revision. Other matching
buffers can use the same in-flight result. For CLI startup, use the buffer
selected by `_init_windows`. Additional CLI files can start their load when
displayed. The worker loads the `Language`, checks its ABI, and reads and compiles
the highlight query. Give it the configuration it needs before spawning and
release editor locks before compilation. Report a failed grammar load once and
leave the buffer editable. A missing highlight query is a valid grammar-only result.
A broken query should report its grammar, file and diagnostic location while the
grammar can still provide a syntax tree. [Initial window](rsvim_core/src/evloop.rs#L520) · [Blocking operation helper](rsvim_core/src/js/ops.rs#L249) · [Tree-sitter ABI validation](https://docs.rs/tree-sitter/0.27.1/tree_sitter/struct.Parser.html#method.set_language)

**Share the language and compiled query.** Store `Language` and `Option<Arc<Query>>`
per grammar configuration. Each buffer keeps its own mutable `Parser`, `Tree`,
edit queue, and captures. The worker uses its own `QueryCursor`. The upstream
loader already pairs `find_language_configurations_at_path` with
`language_for_configuration` and a per-language `OnceCell`. The current direct
`load_language_at_path` call bypasses that in-memory cache. Reusing the upstream
configuration APIs or keeping an equivalent per-entry cache in `SyntaxManager`
can avoid repeated native loads. If multiple source revisions can provide the
same grammar name, account for the loader's name-based disk library path as well
as the in-memory cache key. [Parser state](rsvim_core/src/syntax.rs#L128) · [Upstream configuration and cache](https://docs.rs/tree-sitter-loader/0.27.1/src/tree_sitter_loader/loader.rs.html#1043) · [Upstream library naming](https://docs.rs/tree-sitter-loader/0.27.1/src/tree_sitter_loader/loader.rs.html#1082) · [Query thread-safety](https://docs.rs/tree-sitter/0.27.1/tree_sitter/struct.Query.html#trait-implementations)

**Attach the result on the editor thread.** After the worker returns, register
the result and revisit eligible existing buffers. Check `BufferId` and the
current grammar selection or configuration revision before attaching. Build the
initial `SyntaxEdit::New` from the buffer's current Rope and edit version at
attachment time. Edits made while loading are already in that snapshot. For an
explicit async load, publish the registry entry and queue any eligible attachments
before resolving the JavaScript Promise. Use the existing syntax-edit request and
parse completion to drive repainting. This extends the ownership model in
[section 9](#92-editor-thread-ownership-and-background-results).
[JS completion](rsvim_core/src/js.rs#L391) · [Syntax scheduling](rsvim_core/src/evloop.rs#L649) · [Dirty flag](rsvim_core/src/evloop.rs#L252)

### 10.4 Implementation order and regression coverage

1. Run native loading for `loadParser()` on the blocking pool and give both
   explicit load APIs a common attachment path. Control completion order in a
   test so a buffer opens and changes before its grammar finishes loading.
   Assert that the first tree and captures describe the edited contents and
   that the registry is available immediately after the Promise resolves.
   Exercise removal or a grammar selection change before completion.
2. Load each manifest entry by its own path and share the compiled highlight
   query. Exercise a multi-grammar fixture with distinct parser sources, a failed
   native load, and a valid grammar with a missing or invalid highlights query.
3. Add metadata-only registration and the first-visible-buffer trigger. Verify
   that startup skips unused registrations and hidden buffers, same-language
   buffers share one load and query compilation, and a hidden buffer receives
   syntax when displayed.

Keep the existing query-on-incremental-tree path for this change. The standard
`tree-sitter-highlight` API includes injection handling and parses the supplied
source itself. Switching to it would change parser ownership and how the current
incremental tree is used. Benchmark cold and warm native caches separately, and
record time to the first editable frame and time to the first highlighted frame.
Use those results to evaluate precompiled parser artifacts or viewport-limited
queries as follow-up improvements. [Current capture generation](rsvim_core/src/syntax.rs#L1170) · [Upstream highlighter](https://docs.rs/tree-sitter-highlight/0.27.1/src/tree_sitter_highlight/highlight.rs.html#294)

---

## 附录 A：probe 测试与输出

**第二轮（`0634d45`）**另有三组 probe，同样在临时 worktree 里运行，主仓库未改动：`/tmp/rsvim-review2-probes/zz_review2_probe_tests.rs`（binding / TS：p1、p1b、p2、p3，对应 J1–J8）、`/tmp/rsvim-review2-probes/review_probe_tests.rs` 与 `release_semantics_output.txt`（ui：U8、U15、U16、U17、U18，debug 与"release 语义"各跑一遍）。还有两次真实二进制 pty 运行（`rsvim /etc/shadow`、`import.meta` 探测），见 §1.2 表格。下面第一轮的 probe 说明保持原样。

probe 是在临时 worktree（`git worktree add --detach /tmp/rsvim-review-probe HEAD`，用符号链接接入 `tests_and_benchmarks`）里跑的，共享主仓库的 `target/` 以复用依赖编译。**没有修改你的工作区。** 评审结束后 worktree 已移除，probe 源码另存在 `/tmp/rsvim-review-probes/review_probe{,2,3}_tests.rs`。要复现，把这三个文件放进 `rsvim_core/src/js/`，并在 `js.rs` 末尾为每个文件加上 `#[cfg(test)] mod review_probeN_tests;`（N 依次为空、2、3），然后执行 `cargo test -p rsvim_core --lib review_probe -- --nocapture --test-threads=1`。

probe 1/2 基于 `crate::tests::js::make_js_runtime()`（`TestJs`），用 `js.runtime.execute_module(abs_path, None)` 走真实的 QuickJS 加 loader 链路；probe 3 基于 `crate::tests::evloop::make_event_loop(80, 24, ..)` 和 `MockEventReader` 注入按键，走真实的事件循环与 FSM。

| probe                                                               | 输入                                                                                         | 输出（HEAD `27c7d2c`）                                                                                                                                                            | 结论                                                                                               |
| ------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| E `probe_nested_relative_import`                                    | `main.js: import {B} from './utils/a.js'`                                                    | `Err("Uncaught ReferenceError: Error resolving module './utils/a.js' from '/tmp/.tmpUaVmvD/main.js'")`                                                                            | C1 ✅                                                                                              |
| （现有测试）`module_map_tests::test_static_import::xdg_config_dir1` | `rsvim.js: import * as util from "./util.js"`                                                | `right: Some("Uncaught ReferenceError: Error resolving module './util.js' from '/tmp/.tmpY5L938/rsvim/rsvim.js'")`                                                                | C1 ✅                                                                                              |
| C `probe_read_then_close_race`                                      | `const p = fs_read(rid, buf); fs_close(rid); return p;`                                      | `thread 'tokio-rt-worker' panicked at rsvim_core/src/js/binding/fs/internal.rs:311:3` / `Err("fs.read task: task 4 panicked with message \"assertion failed: res.is_some()\"")`   | C2 ✅                                                                                              |
| F `probe2_json_abs`                                                 | `d1.json = {"b": "${globalThis.__pwned = 42}"}`，用绝对路径导入                              | `r1=Ok(())`，`__pwned="42"`，`__b="42"`                                                                                                                                           | H1 ✅（代码被执行）                                                                                |
| G `probe2_json_abs`                                                 | `d2.json = {"a": "say \"hi\""}`                                                              | `Err("Uncaught SyntaxError: Expected ',' or '}' after property value in JSON at position 12 …")`                                                                                  | H1 ✅                                                                                              |
| H `probe2_web_apis`                                                 | `new TextDecoder().decode(new TextEncoder().encode("hello").subarray(1,3))`                  | `"hello"`（期望 `"el"`）                                                                                                                                                          | H2 ✅                                                                                              |
| I `probe2_web_apis`                                                 | `b = Uint8Array(8).fill(120); encodeInto("hi", b.subarray(4))`                               | `"hixxxxxx"`（期望 `"xxxxhixx"`）                                                                                                                                                 | H2 ✅                                                                                              |
| J `probe2_web_apis`                                                 | `encodeInto("€", new Uint8Array(2))`                                                         | `[2,2,226,130]`（期望 `[0,0,0,0]`）                                                                                                                                               | H2 ✅                                                                                              |
| K `probe2_web_apis`                                                 | `clearTimeout(undefined)`                                                                    | `threw: Error: clearTimeout: ID must be an integer`                                                                                                                               | §4.4 ✅                                                                                            |
| M `probe2_exports_conditions`                                       | `pkg2: exports {".": {"default": …}}` / `pkg: exports {".": {"import": …, "require": …}}`    | `default-cond=Ok(())`，`import-cond=Err("… Error resolving module 'pkg' …")`                                                                                                      | H6 ✅                                                                                              |
| B `probe_microtask_throw_in_module_is_swallowed`                    | 模块顶层和 timer 里各执行一次 `queueMicrotask(() => { throw … })`                            | 两条都报告了：`["Uncaught Error: LOST_IN_MODULE (…main.js:1:34)", "Uncaught Error: SEEN_IN_TIMER (…main.js:2:51)"]`                                                               | **假设被推翻**：TS 包装层 catch 后 `reportError`，普通用户看不到吞异常。M6 只影响不可 catch 的异常 |
| 真实二进制                                                          | `HOME=<tmp> XDG_CONFIG_HOME=<tmp> script -qec "target/debug/rsvim /tmp/rsvim-probe-run/dir"` | exit 101，`location: Location { file: "rsvim_core/src/evloop.rs", line: 652, column: 60 }`，`payload: Any { .. }`                                                                 | C4 ✅、H5（消息丢失）✅                                                                            |
| P3 `probe3_colon_then_left`                                         | 80x24 终端，按键 `:`、`←`                                                                    | `panicked at rsvim_core/src/state/ops/cursor_ops.rs:275:3: assertion failed: line_idx < viewport.end_line_idx()`                                                                  | C3 ✅（任意尺寸终端都会触发）                                                                      |
| 完整测试套件（第一轮）                                              | `cargo test -p rsvim_core --lib`                                                             | `715 passed; 13 failed`                                                                                                                                                           | §6.1                                                                                               |
| 完整测试套件（第二轮，HEAD `0634d45`）                              | `cargo nextest run --workspace --no-fail-fast`                                               | `722 tests: 709 passed, 13 failed`，分类见 §1.2                                                                                                                                   | §6.1                                                                                               |
| p1 / p1b（第二轮）                                                  | `fs.openSync(p); f.close(); f.readSync(buf)` / `writeSync`                                   | `panicked at …internal.rs:311:3: assertion failed: res.is_some()` / `…:433:3`                                                                                                     | J1 ✅                                                                                              |
| p2（第二轮）                                                        | 同样传 `{mode:0o700}` 调 `mkdir` 与 `mkdirSync`                                              | 异步 755，同步 700                                                                                                                                                                | J2 ✅                                                                                              |
| p3（第二轮）                                                        | `DirEntry`、`wait()` 返回值、`env:{A:undefined}`、`printf '\377abc'`、`using`+`close()`      | `fileName=undefined name=a.txt`；`exit=undefined code=0`；`TypeError … 'undefined' into type 'string'`；`stream did not contain valid UTF-8`；`using+close threw: already closed` | J3 / J4 / J7 / J8 ✅                                                                               |
| `rsvim /etc/shadow`（第二轮，pty）                                  | 不可读文件                                                                                   | exit 101，`evloop.rs:652:60`                                                                                                                                                      | C4 ✅                                                                                              |
| import.meta 探测（第二轮，pty）                                     | `rsvim.js` 里 `cmd.echo(Object.keys(import.meta) …)`                                         | `keys=[] url=undefined main=undefined`                                                                                                                                            | H12 ✅                                                                                             |
| ui probe（第二轮，release 语义）                                    | 空行 `j` + `a` + `Z`；CRLF 空行 `iZ`；wrap 下连按 `<Del>`                                    | `["abc\n","\n","Zxyz\n"]`；`["abcdef\r\n","\r","Z\n","xyz\r\n"]`；start_col 停在 51、短行被隐藏                                                                                   | U15 / U16 / U8 ✅                                                                                  |

## 附录 B：主要参照位置

| 主题                                                    | 参照                                                                                           |
| ------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| QuickJS 拥有模块图，host 只写 resolver/loader           | `js-runtime-modules.md` §2.2、`js-engine.md` §11.3                                             |
| checkpoint / liveness / 退出判定                        | `js-runtime-event-loop.md` §4.9、§8、§9                                                        |
| LLRT 的 job/future 驱动与 `idle()`                      | `js-runtime-event-loop.md` §5.5；`rquickjs-core/src/runtime/async.rs`                          |
| Deno 的 `PromiseId` 与 liveness                         | `js-runtime-event-loop.md` §5.4；`deno/libs/core/runtime/jsruntime.rs` `EventLoopPendingState` |
| Deno 的 `ext:` 内部模块限制                             | `deno/libs/core/modules/map.rs:1520-1549`                                                      |
| Deno 的条件导出默认值                                   | `deno/libs/node_resolver/resolution.rs:80-95`                                                  |
| Node 的 `clearTimeout`                                  | `node/lib/timers.js:144-156`                                                                   |
| Node 的 `TIMEOUT_MAX` 溢出处理                          | `node/lib/internal/timers.js:220-242`                                                          |
| LLRT 的 JSON 模块（type:json + 转义）                   | `llrt/llrt_modules/src/package/loader.rs:89-107`                                               |
| LLRT 的 ESM `import` 条件                               | `llrt/llrt_modules/src/package/resolver.rs:745`                                                |
| dune 的 `wrap_json`（H1 的来源）                        | `dune/src/loaders.rs:49-51`                                                                    |
| rquickjs `Promise::finish` / `Ctx::execute_pending_job` | `rquickjs-core-0.14.0/src/value/promise.rs:137-147`、`context/ctx.rs:399-414`                  |
| oxc_resolver 的 `resolve(directory, …)` 与默认选项      | `oxc_resolver-11.21.0/src/lib.rs:217-229`、`options.rs:546-554`                                |
| V8 时代的 `maybe_parent`（C1 的对照）                   | `git show 2e946a7:rsvim_core/src/js/v8/module.rs`（约 263 行）、`v8/hook.rs:29`                |
