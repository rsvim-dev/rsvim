use crate::cli::CliOptions;
use crate::prelude::*;
use crate::state::ops::CursorInsertPayload;
use crate::state::ops::Operation;
use crate::tests::evloop::*;
use crate::tests::log::init as test_log_init;
use crate::tests::tmp::NamedTempFile;
use assert_fs::prelude::FileTouch;
use assert_fs::prelude::FileWriteStr;
use compact_str::ToCompactString;

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_js_echo1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![
    MockOperation::Operation(Operation::GotoCmdlineExMode),
    MockOperation::Operation(Operation::CursorInsert(
      CursorInsertPayload::Text(r#"js Rsvim.cmd.echo(1);"#.to_compact_string()),
    )),
    MockOperation::Operation(Operation::ConfirmExCommandAndGotoNormalMode),
    MockOperation::WaitIdle,
  ];

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), "")]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);

    let actual = contents.message_history_mut().pop();
    info!("actual:{:?}", actual);
    assert!(actual.is_some());
    let actual = actual.unwrap();
    assert_eq!(actual, "1");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_js_throw1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];

  let src: &str = r#"
  throw new Error(1);
    "#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);
    let actual = contents.message_history_mut().pop();
    info!("actual:{:?}", actual);
    assert!(actual.is_some());
    let actual = actual.unwrap();
    assert!(actual.contains("Uncaught Error: 1"));
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_js_invalid1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];

  let src: &str = r#"
  asdf
    "#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);
    let actual = contents.message_history_mut().pop();
    info!("actual:{:?}", actual);
    assert!(actual.is_some());
    let actual = actual.unwrap();
    assert!(actual.contains("Uncaught ReferenceError: asdf is not defined"));
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_buf_write1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![
    MockOperation::Operation(Operation::GotoCmdlineExMode),
    MockOperation::Operation(Operation::CursorInsert(
      CursorInsertPayload::Text("w".to_compact_string()),
    )),
    MockOperation::Operation(Operation::ConfirmExCommandAndGotoNormalMode),
    MockOperation::WaitIdle,
  ];

  let src: &str = r#"
const buf = Rsvim.buf;
const cmd = Rsvim.cmd;
function write(ctx) {
  const bufId = buf.current();
  try {
    const n = buf.writeSync(bufId);
    cmd.echo(`Buffer ${bufId} have been saved, ${n} bytes written.`);
  } catch (e) {
    cmd.echo(`Failed to write buffer ${bufId}: ${e}`);
  }
}

cmd.create("write", write, {}, {alias: "w"});
  "#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let buf_file = tp.join("test.txt");
  let cli_opts = CliOptions::new(false, vec![buf_file]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, cli_opts, &tp);

  event_loop.init()?;
  event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);

    let actual = contents.message_history_mut().pop();
    info!("actual:{:?}", actual);
    assert!(actual.is_some());
    let actual = actual.unwrap();
    assert!(actual.starts_with("Buffer") && actual.ends_with("bytes written."));
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_buf_write2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![
    MockOperation::Operation(Operation::GotoCmdlineExMode),
    MockOperation::Operation(Operation::CursorInsert(
      CursorInsertPayload::Text("w".to_compact_string()),
    )),
    MockOperation::Operation(Operation::ConfirmExCommandAndGotoNormalMode),
    MockOperation::WaitIdle,
  ];

  let src: &str = r#"
const buf = Rsvim.buf;
const cmd = Rsvim.cmd;
function write(ctx) {
  const bufId = ctx.currentBufferId;
  try {
    const n = buf.writeSync(bufId);
    cmd.echo(`Buffer ${bufId} have been saved, ${n} bytes written.`);
  } catch (e) {
    cmd.echo(`Failed to write buffer ${bufId}: ${e}`);
  }
}

cmd.create("write", write, {}, {alias: "w"});
  "#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let buf_file = tp.join("test.txt");
  let cli_opts = CliOptions::new(false, vec![buf_file]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, cli_opts, &tp);

  event_loop.init()?;
  event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);

    let actual = contents.message_history_mut().pop();
    info!("actual:{:?}", actual);
    assert!(actual.is_some());
    let actual = actual.unwrap();
    assert!(actual.starts_with("Buffer") && actual.ends_with("bytes written."));
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_buf_write_failed1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![
    MockOperation::Operation(Operation::GotoCmdlineExMode),
    MockOperation::Operation(Operation::CursorInsert(
      CursorInsertPayload::Text("w".to_compact_string()),
    )),
    MockOperation::Operation(Operation::ConfirmExCommandAndGotoNormalMode),
    MockOperation::WaitIdle,
  ];

  let src: &str = r#"
const buf = Rsvim.buf;
const cmd = Rsvim.cmd;
function write() {
  const bufId = buf.current();
  try {
    const n = buf.writeSync(bufId);
    cmd.echo(`Buffer ${bufId} have been saved, ${n} bytes written.`);
  } catch (e) {
    cmd.echo(`Failed to write buffer ${bufId}: ${e}`);
  }
}

cmd.create("write", write, {}, {alias: "w"});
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
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);

    let actual = contents.message_history_mut().pop();
    info!("actual:{:?}", actual);
    assert!(actual.is_some());
    let actual = actual.unwrap();
    assert!(actual.starts_with("Failed to write buffer"));
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_async_command() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![
    MockOperation::Operation(Operation::GotoCmdlineExMode),
    MockOperation::Operation(Operation::CursorInsert(
      CursorInsertPayload::Text("msg".to_compact_string()),
    )),
    MockOperation::Operation(Operation::ConfirmExCommandAndGotoNormalMode),
    MockOperation::WaitIdle,
  ];

  let tmpfile = NamedTempFile::new("README.md").unwrap();
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World").unwrap();
  info!("tmpfile:{:?}", tmpfile.path());

  let src = format!(
    r#"
const cmd = Rsvim.cmd;
const fs = Rsvim.fs;
async function msg() {{
  try {{
    const f = await fs.open({:?});
    const bytes = new Uint8Array(100);
    const n = await f.read(bytes);
    cmd.echo(`n:${{n}}`);
  }} catch (e) {{
    cmd.echo(`Failed:${{e}}`);
  }}
}}

cmd.create("msg", msg);
  "#,
    tmpfile.path()
  );

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

  let cli_opts = CliOptions::empty();
  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, cli_opts, &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);

    let actual = contents.message_history_mut().pop();
    info!("actual:{:?}", actual);
    assert_eq!(actual.unwrap(), "n:12");
  }

  Ok(())
}

/// Runs each of `commands` as a `:js` command, returns the messages.
async fn run_js_commands(
  root: &Path,
  commands: &[&str],
) -> IoResult<Vec<String>> {
  let mut mocked_ops = vec![];
  for command in commands {
    mocked_ops.push(MockOperation::Operation(Operation::GotoCmdlineExMode));
    mocked_ops.push(MockOperation::Operation(Operation::CursorInsert(
      CursorInsertPayload::Text(format!("js {command}").to_compact_string()),
    )));
    mocked_ops.push(MockOperation::Operation(
      Operation::ConfirmExCommandAndGotoNormalMode,
    ));
    mocked_ops.push(MockOperation::WaitIdle);
  }

  let mut event_loop = make_event_loop(10, 10, CliOptions::empty(), root);
  event_loop.init()?;
  event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  let mut contents = lock!(event_loop.editor.cmdline_text);
  Ok(contents.message_history_mut().drain(..).collect())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_js_scope1() -> IoResult<()> {
  test_log_init();

  // Top-level declarations are local to one `:js`, so declaring them again in
  // the next one does not fail. `var` still becomes a global.
  let _tp = make_configs(vec![(Path::new("rsvim.js"), "")]);
  let messages = run_js_commands(
    _tp.path(),
    &[
      "let x = 1; const y = 1; class C {} function f() {} Rsvim.cmd.echo(x);",
      "let x = 2; const y = 2; class C {} function f() {} Rsvim.cmd.echo(x);",
      "Rsvim.cmd.echo(`${typeof x} ${typeof y} ${typeof C} ${typeof f}`);",
      "var v = 3;",
      "Rsvim.cmd.echo(v);",
    ],
  )
  .await?;
  info!("messages:{messages:?}");
  assert_eq!(
    messages,
    vec!["1", "2", "undefined undefined undefined undefined", "3"]
  );
  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_js_top_level_await1() -> IoResult<()> {
  test_log_init();

  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("util.js"), "export const value = 'util';"),
  ]);
  let util = make_path_config(&_tp).config_home().join("util.js");
  let util = url::Url::from_file_path(util.canonicalize()?).unwrap();
  let import_util = format!(
    "const m = await import({:?}); Rsvim.cmd.echo(m.value);",
    util.as_str()
  );
  // `import()` in `eval` code has `EVAL_INPUT_NAME` as its base.
  let eval_import_util = format!(
    "const u = {:?}; const m = await eval('import(' + JSON.stringify(u) + ')'); Rsvim.cmd.echo('eval ' + m.value);",
    util.as_str()
  );
  let messages = run_js_commands(
    _tp.path(),
    &[
      "const buf = (await import('rsvim:buf')).default; Rsvim.cmd.echo(buf === Rsvim.buf);",
      &import_util,
      &eval_import_util,
      // The source may end with a line comment.
      "Rsvim.cmd.echo(await Promise.resolve(3)); // comment",
    ],
  )
  .await?;
  info!("messages:{messages:?}");
  assert_eq!(messages, vec!["true", "util", "eval util", "3"]);
  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_js_module_syntax_failed1() -> IoResult<()> {
  test_log_init();

  // `:js` runs a script, not a module.
  let _tp = make_configs(vec![(Path::new("rsvim.js"), "")]);
  let messages = run_js_commands(
    _tp.path(),
    &[
      "import buf from 'rsvim:buf';",
      "Rsvim.cmd.echo(import.meta.url);",
    ],
  )
  .await?;
  info!("messages:{messages:?}");
  assert_eq!(messages.len(), 2, "{messages:?}");
  assert!(messages[0].contains("SyntaxError"), "{messages:?}");
  assert!(
    messages[1].contains("import.meta only valid in module code"),
    "{messages:?}"
  );
  Ok(())
}
