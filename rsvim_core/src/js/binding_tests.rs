use crate::cli::CliOptions;
use crate::js::binding::create_internal_object;
use crate::js::binding::install_bindings;
use crate::js::binding::install_globals;
use crate::js::binding::set_function_to;
use crate::prelude::*;
use crate::tests::evloop::*;
use crate::tests::js::make_js_runtime;
use crate::tests::log::init as test_log_init;
use rquickjs::Context;
use rquickjs::Runtime;

#[test]
#[cfg_attr(miri, ignore)]
fn web_globals_install() {
  test_log_init();
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  ctx.with(|ctx| {
    install_globals(&ctx).unwrap();
    // The bootstrap is what makes these globals exist at all: QuickJS itself
    // has neither.
    let kind: String = ctx.eval("typeof globalThis.setTimeout").unwrap();
    assert_eq!(kind, "function");
    let kind: String = ctx.eval("typeof globalThis.TextEncoder").unwrap();
    assert_eq!(kind, "function");
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn internal_object_is_reachable_from_javascript() {
  test_log_init();
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  ctx.with(|ctx| {
    let internal = create_internal_object(&ctx).unwrap();
    set_function_to(&ctx, &internal, "answer", || 42i32).unwrap();
    let answer: i32 = ctx.eval("__InternalRsvimGlobalObject.answer()").unwrap();
    assert_eq!(answer, 42);
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn rsvim_global_install() {
  test_log_init();
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  ctx.with(|ctx| {
    install_bindings(&ctx).unwrap();
    install_globals(&ctx).unwrap();
    let kind: String = ctx.eval("typeof globalThis.Rsvim").unwrap();
    assert_eq!(kind, "object");
    for name in ["buf", "cmd", "events", "fs", "opt", "process", "syn"] {
      let kind: String = ctx.eval(format!("typeof Rsvim.{name}")).unwrap();
      assert_eq!(kind, "object", "Rsvim.{name}");
    }

    // The bundle is self-contained: it needs no module loader, and every
    // API is reachable through the global object.
    for api in [
      "buf.current",
      "cmd.echo",
      "events.EventEmitter",
      "events.once",
      "events.on",
      "fs.open",
      "process.exit",
      "syn.loadParser",
    ] {
      let kind: String = ctx.eval(format!("typeof Rsvim.{api}")).unwrap();
      assert_eq!(kind, "function", "Rsvim.{api}");
    }
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn event_emitter_owns_its_listener_store() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter } = Rsvim.events;
    class Bus extends EventEmitter {}
    const emitter = new EventEmitter();
    let bus = new Bus();
    "#,
  );
  assert!(js.eval::<bool>("bus instanceof EventEmitter"));
  assert!(js.eval::<bool>("bus._events !== emitter._events"));
  assert!(js.eval::<bool>("Object.getPrototypeOf(bus._events) === null"));
  assert_eq!(js.eval::<usize>("Reflect.ownKeys(bus._events).length"), 0);
  assert_eq!(js.eval::<usize>("bus._eventsCount"), 0);

  js.run("const store = new WeakRef(bus._events)");
  js.enter(|ctx| ctx.run_gc());
  assert!(js.eval::<bool>("store.deref() === bus._events"));
  js.run("bus = null");
  js.enter(|ctx| ctx.run_gc());
  assert!(js.eval::<bool>("store.deref() === undefined"));
}

#[test]
#[cfg_attr(miri, ignore)]
fn event_emitter_on_and_once() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter } = Rsvim.events;
    class Bus extends EventEmitter {}
    const bus = new Bus();
    const tick = Symbol("tick");
    const calls = [];
    function first(n, text) {
      calls.push([this === bus, n, text]);
      if (n === 1) this.emit(tick, 2, "nested");
    }
    function once(n) { calls.push([this === bus, n]); }
    const result = bus.on(tick, first).once(tick, once);
    const wrapper = bus.rawListeners(tick)[1];
    "#,
  );
  assert!(js.eval::<bool>("result === bus && bus.on === bus.addListener"));
  assert!(js.eval::<bool>("bus.listeners(tick)[1] === once"));
  assert!(js.eval::<bool>("wrapper !== once && wrapper.listener === once"));
  assert!(!js.eval::<bool>("bus.emit(Symbol('tick'))"));
  assert!(js.eval::<bool>("bus.emit(tick, 1, 'outer')"));
  assert!(js.eval::<bool>("bus.emit(tick, 3, 'again')"));
  assert_eq!(
    js.eval::<String>("JSON.stringify(calls)"),
    r#"[[true,1,"outer"],[true,2,"nested"],[true,2],[true,3,"again"]]"#
  );
  assert!(js.eval::<bool>("bus.off(tick, first) === bus"));
  assert!(!js.eval::<bool>("bus.emit(tick)"));
  assert_eq!(js.eval::<usize>("bus._eventsCount"), 0);
  js.run("bus.on(tick, first).once(tick, first).off(tick, first)");
  assert!(js.eval::<bool>("bus.rawListeners(tick)[0] === first"));
  assert_eq!(js.eval::<usize>("bus.listeners(tick).length"), 1);
}

#[test]
#[cfg_attr(miri, ignore)]
fn event_emitter_listener_changes_during_dispatch() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const bus = new Rsvim.events.EventEmitter();
    const log = [];
    function second() { log.push("second"); }
    function first() {
      log.push("first");
      bus.off("data", second);
      bus.on("data", () => log.push("third"));
    }
    bus.once("newListener", (name, fn) => {
      log.push(name, fn === first);
      bus.on(name, () => log.push("before"));
    });
    bus.once("data", first).on("data", second);
    bus.on("removeListener", (name, fn) => {
      if (name === "data") log.push("removed", fn.name);
    });
    bus.emit("data");
    bus.emit("data");
    "#,
  );
  assert_eq!(
    js.eval::<String>("log.join(',')"),
    "data,true,before,removed,first,first,removed,second,second,before,third"
  );
  for method in ["on", "once"] {
    let code = js.eval::<String>(&format!(
      "try {{ bus.{method}('data', null) }} catch (e) {{ e.code }}"
    ));
    assert_eq!(code, "ERR_INVALID_ARG_TYPE");
  }
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn event_emitter_wait_for_one_event() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter, once } = Rsvim.events;
    const bus = new EventEmitter();
    const error = new Error("failed");
    const ready = once(bus, "ready");
    bus.emit("ready", 7, "ok");
    "#,
  );
  assert!(js.eval::<bool>("EventEmitter.once === once"));
  assert_eq!(js.eval::<usize>("bus._eventsCount"), 0);
  js.settle("ready").await.unwrap();
  assert_eq!(js.eval::<String>("JSON.stringify(__value)"), r#"[7,"ok"]"#);
  js.run(
    r#"
    const failed = EventEmitter.once(bus, "ready");
    const caught = once(bus, "error");
    bus.emit("error", error);
    "#,
  );
  assert_eq!(js.settle("failed").await.unwrap_err(), "failed");
  assert!(js.eval::<bool>("__value === error"));
  js.settle("caught").await.unwrap();
  assert!(js.eval::<bool>("__value[0] === error"));
  assert_eq!(js.eval::<usize>("bus._eventsCount"), 0);
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn event_emitter_iterate_events() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter, on } = Rsvim.events;
    const bus = new EventEmitter();
    const log = [];
    bus.pause = () => log.push("pause");
    bus.resume = () => log.push("resume");
    const it = on(bus, "data", { close: ["end"], highWaterMark: 1 });
    const first = it.next();
    bus.emit("data", 1, "one");
    bus.emit("data", 2);
    bus.emit("data", 3);
    "#,
  );
  assert!(js.eval::<bool>("EventEmitter.on === on"));
  assert_eq!(js.eval::<String>("log.join()"), "pause");
  js.settle("Promise.all([first, it.next(), it.next()])")
    .await
    .unwrap();
  assert_eq!(
    js.eval::<String>("JSON.stringify(__value.map(r => r.value))"),
    r#"[[1,"one"],[2],[3]]"#
  );
  assert_eq!(js.eval::<String>("log.join()"), "pause,resume");
  js.run("const end = it.next(); bus.emit('end')");
  js.settle("end").await.unwrap();
  assert!(js.eval::<bool>("__value.done && bus._eventsCount === 0"));
  js.settle(
    r#"(async () => {
      const stream = EventEmitter.on(bus, "data");
      bus.emit("data", 4);
      for await (const [value] of stream) return value;
    })()"#,
  )
  .await
  .unwrap();
  assert!(js.eval::<bool>("__value === 4 && bus._eventsCount === 0"));
  js.run("const failed = on(bus, 'data'); bus.emit('error', new Error('x'))");
  assert_eq!(js.settle("failed.next()").await.unwrap_err(), "x");
  js.settle("failed.next()").await.unwrap();
  assert!(js.eval::<bool>("__value.done && bus._eventsCount === 0"));
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn event_emitter_cleanup_during_registration() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter, on, once } = Rsvim.events;
    const bus = new EventEmitter();
    const err = new Error("declined");
    bus.on("newListener", name => {
      if (name === "error") bus.emit("ready", 42);
      if (name === "end") throw err;
    });
    const ready = once(bus, "ready");
    "#,
  );
  js.settle("ready").await.unwrap();
  assert!(js.eval::<bool>("__value[0] === 42 && bus._eventsCount === 1"));
  assert!(js.eval::<bool>(
    "try { on(bus, 'data', { close: ['end'] }); false } catch (e) { e === err }"
  ));
  assert_eq!(js.eval::<usize>("bus._eventsCount"), 1);
  assert!(js.eval::<bool>(
    "try { bus.emit('error', err); false } catch (e) { e === err }"
  ));
  js.run("const payload = Object.create(null)");
  assert!(js.eval::<bool>(
    r#"
    try { bus.emit("error", payload); false }
    catch (e) { e.code === "ERR_UNHANDLED_ERROR" && e.context === payload }
    "#
  ));
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn event_emitter_cleanup_after_hook_errors() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter, on, once } = Rsvim.events;
    const bus = new EventEmitter();
    const hook = () => { throw new Error("hook"); };
    bus.on("newListener", name => { if (name === "error") hook(); });
    "#,
  );
  assert_eq!(js.settle("once(bus, 'data')").await.unwrap_err(), "hook");
  assert!(!js.eval::<bool>("bus.emit('data')"));
  js.run(
    r#"
    bus.removeAllListeners().on("removeListener", hook);
    const it = on(bus, "data", { close: ["end"] });
    const reads = Promise.all([it.next(), it.next()]);
    "#,
  );
  assert_eq!(js.settle("it.return()").await.unwrap_err(), "hook");
  js.settle("reads").await.unwrap();
  assert!(js.eval::<bool>("__value.every(result => result.done)"));
  assert_eq!(
    js.eval::<String>("bus.eventNames().join()"),
    "removeListener"
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn rsvim_global_from_config() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![MockOperation::WaitIdle];

  // No `import`: the config uses the `Rsvim` global object only.
  let src: &str = r#"
  setTimeout(() => {
    const buf1 = Rsvim.buf.current();
    if (typeof buf1 !== "number" || buf1 <= 0) {
      throw new Error(`Rsvim.buf.current() ${buf1} is not a buffer ID`);
    }
    const buf = Rsvim.buf;
    const buf2 = buf.current();
    if (buf2 !== buf1) {
      throw new Error(`buf.current() ${buf2} != Rsvim.buf.current() ${buf1}`);
    }
  }, 1);
    "#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop = make_event_loop(
    terminal_cols,
    terminal_rows,
    CliOptions::new(false, vec![Path::new("README.md").to_path_buf()]),
    &_tp,
  );

  event_loop.init()?;
  event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let payload = contents.message().rope().to_string();
    info!("After payload:{payload:?}");
    let payload = payload.trim();
    assert!(payload.is_empty());
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn rsvim_core_module_is_not_importable() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 50_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![MockOperation::WaitIdle];

  // The `rsvim:*` core modules are removed, the `Rsvim` global object is the
  // only way to reach the editor APIs.
  let src: &str = r#"
  import buf from "rsvim:buf";
    "#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let payload = contents.message().rope().to_string();
    info!("After payload:{payload:?}");
    assert!(payload.contains("Error resolving module 'rsvim:buf'"));
  }

  Ok(())
}
