use crate::cli::CliOptions;
use crate::js::binding::create_internal_object;
use crate::js::binding::install_bindings;
use crate::js::binding::install_globals;
use crate::js::binding::set_function_to;
use crate::prelude::*;
use crate::tests::evloop::*;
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
