# 单元测试失败分析

## 1. 测试结果

`just test` 对应的配方是 `cargo nextest run --no-capture`，没有带 `--no-fail-fast`，因此会在第一个失败处中止（本次只跑到第 175/722 个测试）。用下面命令跑完整套件：

```sh
just test --no-fail-fast
```

结果：**722 个测试，709 通过，13 失败，0 跳过**。

失败的 13 个测试：

| 分类 | 测试 |
| --- | --- |
| `encodeInto` | `js::binding::global::text_encoder_tests::test_encode2` |
| `encodeInto` | `js::binding::global::text_encoder_tests::test_encode3` |
| `import.meta` | `js::module::fs_loader_tests::test_import_meta::property1` |
| `import.meta` | `js::module::fs_loader_tests::test_import_meta::resolve_failed1` |
| 相对 import 解析 | `js::module::fs_loader_tests::test_static_import::home_dir1` |
| 相对 import 解析 | `js::module::fs_loader_tests::test_static_import::home_dir2` |
| 相对 import 解析 | `js::module::fs_loader_tests::test_static_import::xdg_config_dir1` |
| 相对 import 解析 | `js::module::fs_loader_tests::test_static_import::xdg_config_dir2` |
| 相对 import 解析 | `js::module::fs_loader_tests::test_static_import::xdg_config_dir3` |
| 相对 import 解析 | `js::module::fs_loader_tests::test_static_import::xdg_config_dir4` |
| 相对 import 解析 | `js::module::fs_loader_tests::test_static_import::xdg_config_dir5` |
| 错误文案 | `js::module::fs_loader_tests::test_static_import::home_dir_failed1` |
| 错误文案 | `js::module::fs_loader_tests::test_static_import::home_dir_failed2` |

## 2. 开始报错的提交

13 个失败全部可以追溯到同一个提交：

```
faea828  refactor(js): run javascript through a host-owned event loop
         2026-11-27 05:32:02 +0800
```

这个提交把默认 JS 引擎从 V8 切换为 QuickJS-ng，同时删除了 V8 侧的模块加载器和 `import.meta` 钩子。

### 验证方法

在 `faea828` 及其父提交 `c64a7e9` 上分别跑同一组测试（`module_map_tests` 的 static import / import.meta，以及 `text_encoder_tests::test_encode2/3`）：

| 提交 | 测试运行路径 | 结果 |
| --- | --- | --- |
| `c64a7e9`（父提交，仍是 V8） | `js::v8::module::module_map_tests`、`js::v8::binding::global::text_encoder_tests` | **19/19 通过** |
| `faea828`（切换 QuickJS） | `js::module_map_tests`、`js::text_encoder_tests` | **6 通过 / 13 失败**，与当前失败集合完全一致 |

也就是说，缺陷代码有些写得更早，但一直没暴露；`faea828` 引擎切换让旧测试第一次跑在 QuickJS 实现上，从这一刻起套件变红。

之后的 `d27f232`、`e73ab6a`、`25b2b39` 等提交只调整了 loader/binding 内部实现，没有把丢失的行为补回来。

## 3. 失败原因

### 3.1 相对 import 解析失败（7 个）

位置：`rsvim_core/src/js/module/fs_loader.rs:126-142`

```rust
fn resolve_impl(
  &self,
  resolver: &OxcResolver,
  base: &str,
  specifier: &str,
) -> TheResult<ModulePath> {
  let base = Path::new(base).to_path_buf();   // base 是导入方模块的“文件路径”
  ...
  match resolver.resolve(&base, specifier) {  // oxc_resolver 需要的是“目录”
```

`oxc_resolver::Resolver::resolve(directory, specifier)` 的第一个参数必须是绝对**目录**（crate 文档："`directory` must be an absolute path to a directory"）。这里传入的是导入方模块的文件路径，例如 `/home/u/.config/rsvim/rsvim.js`，于是 `import "./util.js"` 被解析成 `<...>/rsvim.js/util.js`，必然失败。

V8 版本在解析前会先取父目录：

- `main` 的 `rsvim_core/src/js/module.rs:265`：`let base = paths::maybe_parent(&filename)...`
- `main` 的 `rsvim_core/src/js/hook.rs:114`：同样调用 `paths::maybe_parent`

移植到 QuickJS 时这一句 `maybe_parent` 丢失了。`util/paths.rs:10` 中的 `maybe_parent` 仍然存在，只是调用点没有接回来。

运行时错误形如：

```
Uncaught ReferenceError: Error resolving module './utils/a.js' from '/tmp/.../rsvim.js'
```

### 3.2 `import.meta` 为空（2 个）

`main` 上 `import.meta` 由 V8 钩子 `host_initialize_import_meta_object_cb` 提供（`rsvim_core/src/js/hook.rs`），包含 `url`、`filename`、`dirname`、`main`、`resolve`。

`faea828` 删除了 `rsvim_core/src/js/v8/hook.rs`，QuickJS 侧没有任何替代实现（rquickjs 0.14 只暴露 `Module::meta()`，rsvim 也没有向其中写入属性）。因此 `import.meta` 是空对象：

- `property1`：期望消息历史 1 条，实际 5 条——`url`/`filename`/`dirname`/`main` 全是 `undefined`。
- `resolve_failed1`：`import.meta.resolve` 是 `undefined`，抛出的是别的错误，而不是测试期望的 `TypeError: Module \`undefined\` not found`。

### 3.3 错误文案漂移（2 个）

测试断言的是 V8 时代的错误文案：

- `rsvim_core/src/js/module/fs_loader_tests.rs:1993`
- `rsvim_core/src/js/module/fs_loader_tests.rs:2252`

```rust
assert!(actual.contains("Uncaught Error: Module "));
```

而 rquickjs 格式化解析失败的文案是 `Error resolving module '<specifier>' from '<base>'`（`rquickjs-core-0.14.0/src/result.rs:440`）。

这两个是负向测试（被导入的模块本来就该解析失败），失败点是文案不匹配。**即使修好 3.1，它们仍会失败**，需要更新断言，或让错误输出统一成期望的格式。

### 3.4 `TextEncoder.encodeInto` 的 read/written 语义错误（2 个）

位置：`rsvim_core/src/js/binding/global/text_encoder.rs:42-56`

```rust
let bytes = payload.0.into_bytes();
let n = copy_into_array_buffer(&buffer, &bytes)...;

let result = Object::new(ctx.clone())?;
result.set("read", n)?;
result.set("written", n)?;
```

按 Encoding 标准：

- `read` = 从源字符串消耗的 **UTF-16 code unit** 数；
- `written` = 写入目标的 **UTF-8 字节**数；
- 放不下的字符不能写入，也不能把一个多字节字符截成两半。

当前实现把两者都设成“复制的 UTF-8 字节数”，所以：

- `test_encode2`：`"你好，世界！"` 是 6 个 code unit / 18 个 UTF-8 字节，期望 `read=6, written=18`，实际 `read=18, written=18`。
- `test_encode3`：18 字节写进 17 字节 buffer，期望 `read=5, written=15`（第 6 个 3 字节字符放不下就不写），实际 `read=17, written=17`，还写出了半个 UTF-8 字符。

这段错误实现最早出现在 `783854f`（"feat(js): port the encoding and microtask globals to rqjs"，2026-11-26），但当时测试仍跑在 V8 上，没有暴露；`faea828` 切换引擎后才开始失败。

另有一个相关但不会导致上述两个测试失败的隐患：`src/00__web.ts:71` 传给 Rust 的是 `dest.buffer` 而不是视图本身，`byteOffset/byteLength` 被忽略（review.md 中的 H2）。这部分在 `main` 的 `ea04df2` 就已存在，不属于本次回归。

## 4. 备注

- 仓库中的 `review.md` 将这些问题记为 C1、H2、H12 以及“错误文案漂移”，与本文定位一致。
- 结论汇总：
  - 相对 import（7 个）：缺 `maybe_parent(base)`。
  - `import.meta`（2 个）：V8 钩子被删，QuickJS 侧未实现。
  - 错误文案（2 个）：测试断言未随引擎切换更新。
  - `encodeInto`（2 个）：`read`/`written` 都写成了字节数。
