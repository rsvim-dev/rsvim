use crate::tests::js::make_js_runtime;
use crate::tests::log::init as test_log_init;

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
  assert_eq!(js.eval::<usize>("bus.eventNames().length"), 0);
  js.run(
    r#"
    bus.once("__proto__", function listener() {});
    const owner = new WeakRef(bus);
    const wrapper = new WeakRef(bus.rawListeners("__proto__")[0]);
    "#,
  );
  assert!(!js.eval::<bool>("emitter.emit('__proto__')"));
  js.enter(|ctx| ctx.run_gc());
  assert!(
    js.eval::<bool>("wrapper.deref() === bus.rawListeners('__proto__')[0]")
  );
  js.run("bus = null");
  js.enter(|ctx| ctx.run_gc());
  assert!(js.eval::<bool>("owner.deref() === undefined"));
  assert!(js.eval::<bool>("wrapper.deref() === undefined"));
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
  assert_eq!(js.eval::<usize>("bus.eventNames().length"), 0);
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
  assert_eq!(js.eval::<usize>("bus.eventNames().length"), 0);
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
  assert_eq!(js.eval::<usize>("bus.eventNames().length"), 0);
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
  assert!(js.eval::<bool>("__value.done && bus.eventNames().length === 0"));
  js.settle(
    r#"(async () => {
      const stream = EventEmitter.on(bus, "data");
      bus.emit("data", 4);
      for await (const [value] of stream) return value;
    })()"#,
  )
  .await
  .unwrap();
  assert!(js.eval::<bool>("__value === 4 && bus.eventNames().length === 0"));
  js.run("const failed = on(bus, 'data'); bus.emit('error', new Error('x'))");
  assert_eq!(js.settle("failed.next()").await.unwrap_err(), "x");
  js.settle("failed.next()").await.unwrap();
  assert!(js.eval::<bool>("__value.done && bus.eventNames().length === 0"));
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
  assert!(
    js.eval::<bool>("__value[0] === 42 && bus.eventNames().length === 1")
  );
  assert!(js.eval::<bool>(
    "try { on(bus, 'data', { close: ['end'] }); false } catch (e) { e === err }"
  ));
  assert_eq!(js.eval::<usize>("bus.eventNames().length"), 1);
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

#[test]
#[cfg_attr(miri, ignore)]
fn event_emitter_nested_dispatch_uses_current_list() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const bus = new Rsvim.events.EventEmitter();
    const log = [];
    function first(n) {
      log.push("a" + n);
      if (n === 1) {
        bus.off("tick", second).on("tick", third);
        bus.emit("tick", 2);
      }
    }
    function second(n) { log.push("b" + n); }
    function third(n) { log.push("c" + n); }
    bus.on("tick", first).on("tick", second);
    bus.once("tick", n => log.push("once" + n));
    bus.emit("tick", 1);
    bus.emit("tick", 3);
    "#,
  );
  assert_eq!(js.eval::<String>("log.join()"), "a1,a2,once2,c2,b1,a3,c3");
  js.run(
    r#"
    const failure = new Error("stop");
    bus.prependOnceListener("tick", () => { throw failure; });
    "#,
  );
  assert!(js.eval::<bool>(
    "try { bus.emit('tick', 4); false } catch (e) { e === failure }"
  ));
  assert!(js.eval::<bool>("bus.emit('tick', 5)"));
  assert_eq!(js.eval::<String>("log.slice(7).join()"), "a5,c5");
}

#[test]
#[cfg_attr(miri, ignore)]
fn event_emitter_names_and_bulk_removal() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const bus = new Rsvim.events.EventEmitter();
    const symbol = Symbol("x");
    function first() {}
    function last() {}
    for (const key of ["x", symbol, "10", "2", "__proto__", "undefined"]) {
      bus.on(key, first);
    }
    bus.removeAllListeners(undefined);
    bus.off("x", first).on("x", first).once("x", last);
    const names = bus.eventNames();
    bus.rawListeners("x").pop();
    const removed = [];
    bus.on("removeListener", (key, fn) => removed.push(String(key), fn.name));
    bus.removeAllListeners();
    "#,
  );
  assert_eq!(
    js.eval::<String>("names.slice(0, -1).join()"),
    "2,10,__proto__,x"
  );
  assert!(js.eval::<bool>("names.at(-1) === symbol"));
  assert_eq!(
    js.eval::<String>("removed.join()"),
    "2,first,10,first,__proto__,first,x,last,x,first,Symbol(x),first"
  );
  assert_eq!(js.eval::<usize>("bus.eventNames().length"), 0);
  js.run(
    r#"
    // The last removal hook can repopulate its own event and other slots.
    bus.on("removeListener", name => {
      if (name === "removeListener") {
        bus.on("removeListener", first).on("again", last);
      }
    });
    bus.on("removeListener", last);
    bus.removeAllListeners();
    "#,
  );
  assert_eq!(js.eval::<usize>("bus.eventNames().length"), 0);
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn event_emitter_queues_keep_values_live_and_release_cycles() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter, on } = Rsvim.events;
    let bus = new EventEmitter();
    let it = on(bus, "data");
    const owner = new WeakRef(bus);
    const reads = Promise.all([it.next(), it.next()]);
    "#,
  );
  js.enter(|ctx| ctx.run_gc());
  js.run("bus.emit('data', 1); bus.emit('data', 2)");
  js.settle("reads").await.unwrap();
  assert_eq!(
    js.eval::<String>("__value.map(r => r.value[0]).join()"),
    "1,2"
  );
  js.run(
    r#"
    bus.emit("data", { bus });
    bus.emit("data", { bus });
    it = null;
    "#,
  );
  js.enter(|ctx| ctx.run_gc());
  assert!(js.eval::<bool>("owner.deref() === bus"));
  js.run("bus = null");
  js.enter(|ctx| ctx.run_gc());
  assert!(js.eval::<bool>("owner.deref() === undefined"));
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn event_emitter_rolls_back_before_running_removal_hooks() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter, once, on } = Rsvim.events;
    const failure = new Error("registration");
    class Bus extends EventEmitter {
      on(name, fn) {
        super.on(name, fn);
        if (name === "error") throw failure;
        return this;
      }
    }
    const bus = new Bus();
    "#,
  );
  js.settle("once(bus, 'removeListener')").await.unwrap_err();
  assert!(js.eval::<bool>("__value === failure && !bus.eventNames().length"));
  js.run(
    r#"
    const source = new EventEmitter();
    const it = on(source, "data", { close: ["end"] });
    const waiting = it.next();
    source.on("removeListener", name => {
      if (name === "end") source.emit("error", failure);
    });
    "#,
  );
  js.settle("it.return()").await.unwrap_err();
  assert!(js.eval::<bool>("__value === failure"));
  js.settle("waiting").await.unwrap();
  assert!(js.eval::<bool>(
    "__value.done && source.eventNames().join() === 'removeListener'"
  ));
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn event_emitter_drains_before_resume_error() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run(
    r#"
    const { EventEmitter, on } = Rsvim.events;
    const bus = new EventEmitter();
    const failure = new Error("resume");
    let resumes = 0;
    bus.pause = () => {};
    bus.resume = () => { if (++resumes === 1) throw failure; };
    const it = on(bus, "data", { highWaterMark: 1 });
    bus.emit("data", 1);
    bus.emit("data", 2);
    "#,
  );
  js.settle("Promise.all([it.next(), it.next()])")
    .await
    .unwrap();
  assert_eq!(
    js.eval::<String>("__value.map(r => r.value[0]).join()"),
    "1,2"
  );
  js.settle("it.next()").await.unwrap_err();
  assert!(js.eval::<bool>("__value === failure && resumes === 2"));
  js.settle("it.next()").await.unwrap();
  assert!(js.eval::<bool>("__value.done && !bus.eventNames().length"));
}
