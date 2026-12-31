use crate::cli::CliOptions;
use crate::prelude::*;
use crate::tests::evloop::*;
use crate::tests::js::make_js_runtime;
use crate::tests::log::init as test_log_init;
use crate::tests::tmp::NamedTempFile;
use crate::tests::tmp::TempDir;
use assert_fs::prelude::FileTouch;
use assert_fs::prelude::FileWriteStr;
use assert_fs::prelude::PathChild;
use regex::Regex;

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_open_close1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  tmpfile.touch().unwrap();
  info!("tmpfile:{:?}", tmpfile.path());

  let a = format!("{:?}", tmpfile.path());
  let b = format!("{:?}", tmpfile.path().to_string_lossy().to_string());
  info!("a:{a:?}, b:{b:?}, a.contains(b):{}", a.contains(&b));
  assert!(a.contains(&b));

  let src = format!(
    r#"
  const fs = Rsvim.fs;
  const f = await fs.open({:?});
  if (f.isDisposed) {{
    throw new Error("It cannot be closed");
  }}
  f.close();
  if (!f.isDisposed) {{
    throw new Error("It must be closed");
  }}
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_open_close2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  tmpfile.touch().unwrap();
  info!("tmpfile:{:?}", tmpfile.path());

  let a = format!("{:?}", tmpfile.path());
  let b = format!("{:?}", tmpfile.path().to_string_lossy().to_string());
  info!("a:{a:?}, b:{b:?}, a.contains(b):{}", a.contains(&b));
  assert!(a.contains(&b));

  let src = format!(
    r#"
  const fs = Rsvim.fs;
  using f = fs.openSync({:?});
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_open_close3() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);

  let src = format!(
    r#"
  const fs = Rsvim.fs;
  const f = await fs.open({:?}, {{ create: true, write: true }});
  if (f.isDisposed) {{
    throw new Error("It cannot be closed");
  }}
  f.close();
  if (!f.isDisposed) {{
    throw new Error("It must be closed");
  }}
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
    assert!(tmpfile.exists());
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_open_close4() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);

  let src = format!(
    r#"
  const fs = Rsvim.fs;
  const f = fs.openSync({:?}, {{ create: true, write: true }});
  if (f.isDisposed) {{
    throw new Error("It cannot be closed");
  }}
  f.close();
  if (!f.isDisposed) {{
    throw new Error("It must be closed");
  }}
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
    assert!(tmpfile.exists());
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_open_close_failed1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);

  let src = format!(
    r#"
const cmd = Rsvim.cmd;
const fs = Rsvim.fs;
try {{
  const f = await fs.open({:?});
}} catch (e) {{
  cmd.echo(e);
}}
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert!(actual.contains("Failed to open file"));
    assert!(!tmpfile.exists());
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_open_close_failed2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);

  let src = format!(
    r#"
const cmd = Rsvim.cmd;
const fs = Rsvim.fs;
try {{
  const f = fs.openSync({:?});
}} catch (e) {{
  cmd.echo(e);
}}
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert!(actual.contains("Failed to open file"));
    assert!(!tmpfile.exists());
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_write1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  using f = await fs.open({:?});
  const buf1 = new Uint8Array(100);
  const n1 = await f.read(buf1);
  cmd.echo(`n1:${{n1}}`);

  const buf2 = new Uint8Array(100);
  const n2 = await f.read(buf2);
  cmd.echo(`n2:${{n2}}`);
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "n1:13");
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "n2:0");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_write2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  using f = fs.openSync({:?});
  const buf1 = new Uint8Array(0);
  const n1 = f.readSync(buf1);
  cmd.echo(`n1:${{n1}}`);
  const buf2 = new Uint8Array(100);
  const n2 = f.readSync(buf2);
  cmd.echo(`n2:${{n2}}`);
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "n1:0");
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "n2:13");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_write3() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  using f = await fs.open({:?}, {{create:true,write:true}});
  const buf1 = new TextEncoder().encode("Hello World");
  const n1 = await f.write(buf1);
  cmd.echo(`n1:${{n1}}`);
  const buf2 = new TextEncoder().encode("");
  const n2 = await f.write(buf2);
  cmd.echo(`n2:${{n2}}`);
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "n1:11");
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "n2:0");
    assert_eq!(
      std::fs::read_to_string(tmpfile.path()).unwrap(),
      "Hello World".to_string()
    );
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_write4() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  using f = await fs.open({:?}, {{create:true,write:true}});
  const buf1 = new TextEncoder().encode("Hello World");
  const n1 = f.writeSync(buf1);
  cmd.echo(`n1:${{n1}}`);
  const buf2 = new TextEncoder().encode("");
  const n2 = f.writeSync(buf2);
  cmd.echo(`n2:${{n2}}`);
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "n1:11");
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "n2:0");
    assert_eq!(
      std::fs::read_to_string(tmpfile.path()).unwrap(),
      "Hello World".to_string()
    );
  }

  Ok(())
}

/// A closed `fs.File` throws on every read and write instead of crashing the
/// editor.
#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_write_after_close() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const f = fs.openSync({:?}, {{read:true,write:true}});
  f.close();
  const buf = new Uint8Array(4);
  const attempts = [
    ["readSync", async () => f.readSync(buf)],
    ["read", () => f.read(buf)],
    ["writeSync", async () => f.writeSync(buf)],
    ["write", () => f.write(buf)],
    ["close", async () => f.close()],
  ];
  for (const [name, attempt] of attempts) {{
    try {{
      await attempt();
      cmd.echo(`${{name}}:no error`);
    }} catch (e) {{
      cmd.echo(`${{name}}:${{e.message}}`);
    }}
  }}
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    let mut actual = vec![];
    while let Some(message) = contents.message_history_mut().pop() {
      actual.push(message);
    }
    assert_eq!(
      actual,
      vec![
        "readSync:fs.File.readSync: handle is already closed!",
        "read:fs.File.read: handle is already closed!",
        "writeSync:fs.File.writeSync: handle is already closed!",
        "write:fs.File.write: handle is already closed!",
        "close:fs.File.close: handle is already closed!",
      ]
    );
  }
  assert_eq!(std::fs::read_to_string(tmpfile.path())?, "Hello, World!");

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_file1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const data = await fs.readFile({:?});
  cmd.echo(data);
  cmd.echo(data.byteLength);
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "[object ArrayBuffer]");

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, format!("{}", "Hello, World!".len()));
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_file2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const data = fs.readFileSync({:?});
  cmd.echo(data);
  cmd.echo(data.byteLength);
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "[object ArrayBuffer]");

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, format!("{}", "Hello, World!".len()));
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_text_file1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const data = await fs.readTextFile({:?});
  cmd.echo(data);
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "Hello, World!");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_text_file2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const data = fs.readTextFileSync({:?});
  cmd.echo(data);
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "Hello, World!");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_fs_stat1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const process = Rsvim.process;
  const fstat = await fs.lstat({:?});
  cmd.echo(`fstat created:${{fstat.created}}, accessed:${{fstat.accessed}}, modified:${{fstat.modified}}, isDir:${{fstat.isDir}}, isFile:${{fstat.isFile}}, isSymlink:${{fstat.isSymlink}}, len:${{fstat.len}}, readOnly:${{fstat.readOnly}}`);
  process.exit();
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    let actual = contents.message_history_mut().pop().unwrap();

    let re = Regex::new(r"^fstat created:([^,]+), accessed:([^,]+), modified:([^,]+), isDir:(true|false), isFile:(true|false), isSymlink:(true|false), len:([0-9]+), readOnly:(true|false)$").unwrap();
    assert!(re.is_match(&actual));
  }

  Ok(())
}

#[tokio::test]
#[cfg(target_family = "windows")]
#[cfg_attr(miri, ignore)]
async fn test_fs_stat2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const process = Rsvim.process;
  const fstat = await fs.lstat({:?});
  cmd.echo(`fstat fileAttributes:${{fstat.fileAttributes}}, creationTime:${{fstat.creationTime}}, lastAccessTime:${{fstat.lastAccessTime}}, lastWriteTime:${{fstat.lastWriteTime}}, fileSize:${{fstat.fileSize}}`);
  cmd.echo(`fstat dev:${{fstat.dev}}`);
  process.exit();
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);

    let actual = contents.message_history_mut().pop().unwrap();
    let re = Regex::new(r"^fstat fileAttributes:([0-9]+), creationTime:([0-9]+), lastAccessTime:([0-9]+), lastWriteTime:([0-9]+), fileSize:([0-9]+)$").unwrap();
    assert!(re.is_match(&actual));

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "fstat dev:undefined");
  }

  Ok(())
}

#[tokio::test]
#[cfg(target_family = "unix")]
#[cfg_attr(miri, ignore)]
async fn test_fs_stat3() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmpfile = NamedTempFile::new("README.md").unwrap();
  info!("tmpfile:{:?}", tmpfile);
  tmpfile.touch().unwrap();
  tmpfile.write_str("Hello, World!").unwrap();

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const process = Rsvim.process;
  const fstat = await fs.lstat({:?});
  cmd.echo(`fstat dev:${{fstat.dev}}, ino:${{fstat.ino}}, ino:${{fstat.ino}}, mode:${{fstat.mode}}, nlink:${{fstat.nlink}}, uid:${{fstat.uid}}, gid:${{fstat.gid}}, rdev:${{fstat.rdev}}, size:${{fstat.size}}, atime:${{fstat.atime}}, atimeNsec:${{fstat.atimeNsec}}, mtime:${{fstat.mtime}}, mtimeNsec:${{fstat.mtimeNsec}}, ctime:${{fstat.ctime}}, ctimeNsec:${{fstat.ctimeNsec}}, blksize:${{fstat.blksize}}, blocks:${{fstat.blocks}}`);
  cmd.echo(`fstat fileAttributes:${{fstat.fileAttributes}}`);
  process.exit();
    "#,
    tmpfile.path()
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);

    let actual = contents.message_history_mut().pop().unwrap();
    let re = Regex::new(r"^fstat dev:([0-9]+), ino:([0-9]+), ino:([0-9]+), mode:([0-9]+), nlink:([0-9]+), uid:([0-9]+), gid:([0-9]+), rdev:([0-9]+), size:([0-9]+), atime:([0-9]+), atimeNsec:([0-9]+), mtime:([0-9]+), mtimeNsec:([0-9]+), ctime:([0-9]+), ctimeNsec:([0-9]+), blksize:([0-9]+), blocks:([0-9]+)$").unwrap();
    assert!(re.is_match(&actual));

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "fstat fileAttributes:undefined");
  }

  Ok(())
}

#[tokio::test]
#[cfg(target_family = "unix")]
#[cfg_attr(miri, ignore)]
async fn test_fs_symlink1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmp = TempDir::new().unwrap();
  let original = tmp.child("hello.txt");
  original.touch().unwrap();
  original.write_str("Hello, World!").unwrap();
  let link1 = tmp.child("link1.txt");
  let link2 = tmp.child("link2.txt");

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const process = Rsvim.process;
  await fs.symlink({:?}, {:?});
  const payload1 = await fs.readTextFile({:?});
  cmd.echo(payload1);

  fs.symlinkSync({:?}, {:?});
  const payload2 = await fs.readTextFile({:?});
  cmd.echo(payload2);
  process.exit();
    "#,
    original.path(),
    link1.path(),
    link1.path(),
    original.path(),
    link2.path(),
    link2.path(),
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "Hello, World!");

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "Hello, World!");
  }

  Ok(())
}

#[tokio::test]
#[cfg(target_family = "unix")]
#[cfg_attr(miri, ignore)]
async fn test_fs_symlink2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmp = TempDir::new().unwrap();
  let original = tmp.child("hello.txt");
  original.touch().unwrap();
  original.write_str("Hello, World!").unwrap();
  let link1 = tmp.child("link1.txt");
  let link2 = tmp.child("link2.txt");

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const process = Rsvim.process;
  await fs.symlink({:?}, {:?}, "file");
  const payload1 = await fs.readTextFile({:?});
  cmd.echo(payload1);

  fs.symlinkSync({:?}, {:?}, "file");
  const payload2 = await fs.readTextFile({:?});
  cmd.echo(payload2);
  process.exit();
    "#,
    original.path(),
    link1.path(),
    link1.path(),
    original.path(),
    link2.path(),
    link2.path(),
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "Hello, World!");

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "Hello, World!");
  }

  Ok(())
}

#[tokio::test]
#[cfg(target_family = "windows")]
#[cfg_attr(miri, ignore)]
async fn test_fs_symlink3() -> IoResult<()> {
  use std::os::windows::fs::FileTypeExt;

  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmp = TempDir::new().unwrap();
  let original = tmp.child("hello.txt");
  original.touch().unwrap();
  original.write_str("Hello, World!").unwrap();
  let data = tmp.path().join("target-dir/data");
  std::fs::create_dir_all(&data)?;
  std::fs::write(data.join("marker"), "ok")?;

  let src = format!(
    r#"
  const fs = Rsvim.fs;
  const root = {:?} + "/";
  await fs.symlink(root + "hello.txt", root + "file");
  fs.symlinkSync(root + "hello.txt", root + "file-sync");
  await fs.symlink("target-dir", root + "dir", null);
  fs.symlinkSync("target-dir", root + "dir-sync", undefined);
  await fs.symlink("target-dir/data/marker", root + "slash-file", "file");
  fs.symlinkSync("target-dir/data/marker", root + "slash-file-sync", "file");
  await fs.symlink("target-dir/data", root + "slash-dir", "dir");
  fs.symlinkSync("target-dir/data", root + "slash-dir-sync", "dir");
  await fs.symlink("missing", root + "dangling");
  fs.symlinkSync("missing", root + "dangling-sync");
  await fs.symlink(root + "target-dir", root + "junction", "junction");
  fs.symlinkSync(root + "target-dir", root + "junction-sync", "junction");
  await fs.symlink("target-dir", root + "relative", "junction");
  fs.symlinkSync("target-dir", root + "relative-sync", "junction");
  await fs.symlink("missing", root + "missing-junction", "junction");
  fs.symlinkSync("missing", root + "missing-junction-sync", "junction");
  Rsvim.process.exit();
    "#,
    tmp.path(),
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 0);
  }

  for suffix in ["", "-sync"] {
    let file = tmp.path().join(format!("file{suffix}"));
    assert!(file.symlink_metadata()?.file_type().is_symlink_file());
    assert_eq!(std::fs::read_to_string(file)?, "Hello, World!");

    let dir = tmp.path().join(format!("dir{suffix}"));
    assert!(dir.symlink_metadata()?.file_type().is_symlink_dir());
    assert_eq!(dir.read_link()?, Path::new("target-dir"));
    assert!(dir.is_dir());

    let file = tmp.path().join(format!("slash-file{suffix}"));
    assert_eq!(std::fs::read_to_string(&file)?, "ok");
    assert_eq!(file.read_link()?.as_os_str(), r"target-dir\data\marker");

    let dir = tmp.path().join(format!("slash-dir{suffix}"));
    assert_eq!(std::fs::read_to_string(dir.join("marker"))?, "ok");
    assert_eq!(dir.read_link()?.as_os_str(), r"target-dir\data");

    let dangling = tmp.path().join(format!("dangling{suffix}"));
    assert!(dangling.symlink_metadata()?.file_type().is_symlink_file());
    assert_eq!(dangling.read_link()?, Path::new("missing"));

    let junction = tmp.path().join(format!("junction{suffix}"));
    assert!(junction::exists(&junction)?);
    assert_eq!(
      junction::get_target(junction)?,
      tmp.path().join("target-dir")
    );

    let relative = tmp.path().join(format!("relative{suffix}"));
    assert_eq!(
      junction::get_target(relative)?,
      tmp.path().join("target-dir")
    );

    let missing = tmp.path().join(format!("missing-junction{suffix}"));
    assert_eq!(junction::get_target(missing)?, tmp.path().join("missing"));
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn symlink_rejects_nul_in_either_path() -> IoResult<()> {
  test_log_init();
  let tmp = TempDir::new().unwrap();
  let target = tmp.path().join("target");
  let link = tmp.path().join("link");
  std::fs::create_dir(&target)?;
  let mut js = make_js_runtime();
  js.run(&format!(
    r#"
    const target = {target:?};
    const link = {link:?};
    const suffix = "\0suffix";
    const isInvalidPathError = e =>
      e instanceof TypeError && e.code === "ERR_INVALID_ARG_VALUE";
    "#,
  ));

  for args in ["target + suffix, link", "target, link + suffix"] {
    let rejected = js.eval::<bool>(&format!(
      "try {{ Rsvim.fs.symlinkSync({args}, 'junction'); false }}
       catch (e) {{ isInvalidPathError(e) }}"
    ));
    assert!(rejected, "symlinkSync({args})");

    js.settle(&format!("Rsvim.fs.symlink({args}, 'junction')"))
      .await
      .unwrap_err();
    assert!(
      js.eval::<bool>("isInvalidPathError(__value)"),
      "symlink({args})"
    );
    assert_eq!(
      link.symlink_metadata().unwrap_err().kind(),
      std::io::ErrorKind::NotFound
    );
  }
  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_fs_link1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmp = TempDir::new().unwrap();
  let original = tmp.child("hello.txt");
  original.touch().unwrap();
  original.write_str("Hello, World!").unwrap();
  let link1 = tmp.child("link1.txt");
  let link2 = tmp.child("link2.txt");

  let src = format!(
    r#"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  const process = Rsvim.process;
  await fs.link({:?}, {:?});
  const payload1 = await fs.readTextFile({:?});
  cmd.echo(payload1);

  fs.linkSync({:?}, {:?});
  const payload2 = await fs.readTextFile({:?});
  cmd.echo(payload2);
  process.exit();
    "#,
    original.path(),
    link1.path(),
    link1.path(),
    original.path(),
    link2.path(),
    link2.path(),
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 2);

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "Hello, World!");

    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "Hello, World!");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_fs_mkdir1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmp = TempDir::new().unwrap();
  let target1 = tmp.child("hello");
  let target2 = tmp.child("world");

  let src = format!(
    r#"
  const fs = Rsvim.fs;
  const process = Rsvim.process;
  await fs.mkdir({:?});
  fs.mkdirSync({:?});
  process.exit();
    "#,
    target1.path(),
    target2.path(),
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 0);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_fs_mkdir2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];
  let tmp = TempDir::new().unwrap();
  let target1 = tmp.child("hello").child("world");
  let target2 = tmp.child("good").child("bye");

  let src = format!(
    r#"
  const fs = Rsvim.fs;
  const process = Rsvim.process;
  await fs.mkdir({:?}, {{recursive: true, mode: 0o766}});
  fs.mkdirSync({:?}, {{recursive: true, mode: 0o766}});
  process.exit();
    "#,
    target1.path(),
    target2.path(),
  );
  info!("src:{:?}", src);

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    ._run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 0);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_dir0() -> IoResult<()> {
  test_log_init();

  let target = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../tests_and_benchmarks/tree-sitter-python"
  );
  info!("target:{:?}", target);

  // case-1: pure rust implementation
  {
    match std::fs::read_dir(target) {
      Ok(rd) => {
        // for-in automatically handles `None` returned from `rd`
        for it in rd {
          match it {
            Ok(entry) => {
              info!("case-1 next: {:?}", entry);
            }
            Err(e) => {
              info!("case-1 next failed: {:?}", e);
            }
          }
        }
      }
      Err(e) => {
        info!("case-1 read_dir failed: {:?}", e);
      }
    }
  }

  // case-2: resource table implementation
  {
    match std::fs::read_dir(target) {
      Ok(rd) => {
        let rd_obj = std::sync::Arc::new(std::sync::Mutex::new(rd));
        loop {
          let mut rd_obj2 = rd_obj.lock().unwrap();
          let it = rd_obj2.next();
          match it {
            Some(it2) => match it2 {
              Ok(entry) => {
                info!("case-2 next: {:?}", entry);
              }
              Err(e) => {
                info!("case-2 next failed: {:?}", e);
              }
            },
            None => {
              info!("case-2 next: None");
              break;
            }
          }
        }
      }
      Err(e) => {
        info!("case-2 read_dir failed: {:?}", e);
      }
    }
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_dir1() -> IoResult<()> {
  test_log_init();

  let target = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../tests_and_benchmarks/tree-sitter-python"
  );
  info!("target:{:?}", target);

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];

  let src = format!(
    r###"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  for (const entry of fs.readDirSync({:?})) {{
    cmd.echo(`name:${{entry.name}},file:${{entry.isFile}},dir:${{entry.isDir}},symlink:${{entry.isSymlink}}`);
  }}
"###,
    target
  );

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 28);

    let msg_re = Regex::new(r"^name:.*,file:(?:true|false),dir:(?:true|false),symlink:(?:true|false)$").unwrap();
    for i in 0..n {
      let msg = contents.message_history_mut().pop();
      assert!(msg.is_some());
      let msg = msg.unwrap();
      info!("{}:{:?}", i, msg);
      assert!(msg_re.is_match(&msg));
    }
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_read_dir2() -> IoResult<()> {
  test_log_init();

  let target = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../tests_and_benchmarks/tree-sitter-python"
  );
  info!("target:{:?}", target);

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_events = vec![MockEvent::WaitIdle];

  let src = format!(
    r###"
  const cmd = Rsvim.cmd;
  const fs = Rsvim.fs;
  for await (const entry of fs.readDir({:?})) {{
    cmd.echo(`name:${{entry.name}},file:${{entry.isFile}},dir:${{entry.isDir}},symlink:${{entry.isSymlink}}`);
  }}
"###,
    target
  );

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), &src)]);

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
    assert_eq!(n, 28);

    let msg_re = Regex::new(r"^name:.*,file:(?:true|false),dir:(?:true|false),symlink:(?:true|false)$").unwrap();
    for i in 0..n {
      let msg = contents.message_history_mut().pop();
      assert!(msg.is_some());
      let msg = msg.unwrap();
      info!("{}:{:?}", i, msg);
      assert!(msg_re.is_match(&msg));
    }
  }

  Ok(())
}

use crate::tests::js::with_state;

#[test]
#[cfg_attr(miri, ignore)]
fn open_write_read_close_roundtrip() {
  test_log_init();
  let file = NamedTempFile::new("rqjs-fs.txt").unwrap();
  let path = file.path().to_string_lossy().to_string();
  with_state(|ctx, _state| {
    let src = format!(
        "const file = __InternalRsvimGlobalObject.fs_open_sync({path:?}, {{create:true,read:true,write:true,truncate:true}});
        const buf = new Uint8Array([72, 101, 108, 108, 111]).buffer;
        const n = __InternalRsvimGlobalObject.fs_write_sync(file, buf);
        __InternalRsvimGlobalObject.fs_close(file);
        n;"
      );
    let n: i32 = ctx.eval(src).unwrap();
    assert_eq!(n, 5);
  });
  assert_eq!(std::fs::read_to_string(file.path()).unwrap(), "Hello");
}

#[test]
#[cfg_attr(miri, ignore)]
fn read_sync_fills_the_caller_buffer() {
  test_log_init();
  let file = NamedTempFile::new("rqjs-fs-read.txt").unwrap();
  std::fs::write(file.path(), "abcdef").unwrap();
  let path = file.path().to_string_lossy().to_string();
  with_state(|ctx, _state| {
    let src = format!(
        "const file = __InternalRsvimGlobalObject.fs_open_sync({path:?}, {{read:true}});
        const buf = new ArrayBuffer(6);
        const n = __InternalRsvimGlobalObject.fs_read_sync(file, buf);
        __InternalRsvimGlobalObject.fs_close(file);
        const view = new Uint8Array(buf);
        globalThis.__n = n;
        globalThis.__text = Array.from(view).map(c => String.fromCharCode(c)).join('');"
      );
    ctx.eval::<(), _>(src).unwrap();
    let n: i32 = ctx.eval("globalThis.__n").unwrap();
    let text: String = ctx.eval("globalThis.__text").unwrap();
    assert_eq!(n, 6);
    assert_eq!(text, "abcdef");
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn stat_sync_reports_a_file() {
  test_log_init();
  let file = NamedTempFile::new("rqjs-fs-stat.txt").unwrap();
  std::fs::write(file.path(), "1234").unwrap();
  let path = file.path().to_string_lossy().to_string();
  with_state(|ctx, _state| {
    let src = format!(
      "const meta = __InternalRsvimGlobalObject.fs_stat_sync({path:?});
        globalThis.__meta = meta;"
    );
    ctx.eval::<(), _>(src).unwrap();
    let is_file: bool = ctx.eval("globalThis.__meta.isFile").unwrap();
    let is_dir: bool = ctx.eval("globalThis.__meta.isDir").unwrap();
    let len: u64 = ctx.eval("globalThis.__meta.len").unwrap();
    assert!(is_file);
    assert!(!is_dir);
    assert_eq!(len, 4);
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn read_dir_sync_lists_entries() {
  test_log_init();
  let dir = TempDir::new().unwrap();
  std::fs::write(dir.path().join("a.txt"), "").unwrap();
  let path = dir.path().to_string_lossy().to_string();
  with_state(|ctx, _state| {
    let src = format!(
      "const rid = __InternalRsvimGlobalObject.fs_read_dir_sync({path:?});
        const names = [];
        for (;;) {{
          const entry = __InternalRsvimGlobalObject.fs_read_dir_next_sync(rid);
          if (entry === undefined) {{ break; }}
          names.push(entry.name);
        }}
        __InternalRsvimGlobalObject.fs_read_dir_close(rid);
        names;"
    );
    let names: Vec<String> = ctx.eval(src).unwrap();
    assert_eq!(names, vec!["a.txt".to_string()]);
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn missing_file_is_a_javascript_error() {
  test_log_init();
  with_state(|ctx, _state| {
    let result = ctx.eval::<rquickjs::Object, _>(
      "__InternalRsvimGlobalObject.fs_stat_sync('/nonexistent/rsvim/fs')",
    );
    assert!(result.is_err());
  });
}

/// The binding itself, not only `fs.min.js`, rejects a closed file.
#[test]
#[cfg_attr(miri, ignore)]
fn closed_file_is_a_javascript_error() {
  test_log_init();
  let file = NamedTempFile::new("rqjs-fs-closed.txt").unwrap();
  std::fs::write(file.path(), "abcdef").unwrap();
  let path = file.path().to_string_lossy().to_string();
  with_state(|ctx, _state| {
    let src = format!(
      "const file = __InternalRsvimGlobalObject.fs_open_sync({path:?}, {{read:true,write:true}});
        __InternalRsvimGlobalObject.fs_close(file);
        const errors = [];
        const attempt = (f) => {{
          try {{ f(); errors.push('no error'); }} catch (e) {{ errors.push(e.message); }}
        }};
        attempt(() => __InternalRsvimGlobalObject.fs_read_sync(file, new ArrayBuffer(4)));
        attempt(() => __InternalRsvimGlobalObject.fs_write_sync(file, new ArrayBuffer(4)));
        attempt(() => __InternalRsvimGlobalObject.fs_read(file, new ArrayBuffer(4)));
        attempt(() => __InternalRsvimGlobalObject.fs_write(file, new ArrayBuffer(4)));
        attempt(() => __InternalRsvimGlobalObject.fs_close(file));
        errors;"
    );
    let errors: Vec<String> = ctx.eval(src).unwrap();
    assert_eq!(
      errors,
      vec![
        "fs.readSync: file is already closed",
        "fs.writeSync: file is already closed",
        "fs.read: file is already closed",
        "fs.write: file is already closed",
        "fs.close: file is already closed",
      ]
    );
  });
  assert_eq!(std::fs::read_to_string(file.path()).unwrap(), "abcdef");
}

/// Reading a closed directory is a javascript error, not a panic.
#[test]
#[cfg_attr(miri, ignore)]
fn closed_dir_is_a_javascript_error() {
  test_log_init();
  let dir = TempDir::new().unwrap();
  let path = dir.path().to_string_lossy().to_string();
  with_state(|ctx, _state| {
    let src = format!(
      "const dir = __InternalRsvimGlobalObject.fs_read_dir_sync({path:?});
        __InternalRsvimGlobalObject.fs_read_dir_close(dir);
        const errors = [];
        const attempt = (f) => {{
          try {{ f(); errors.push('no error'); }} catch (e) {{ errors.push(e.message); }}
        }};
        attempt(() => __InternalRsvimGlobalObject.fs_read_dir_next_sync(dir));
        attempt(() => __InternalRsvimGlobalObject.fs_read_dir_next(dir));
        attempt(() => __InternalRsvimGlobalObject.fs_read_dir_close(dir));
        errors;"
    );
    let errors: Vec<String> = ctx.eval(src).unwrap();
    assert_eq!(
      errors,
      vec![
        "fs.readDirNextSync: directory is already closed",
        "fs.readDirNext: directory is already closed",
        "no error",
      ]
    );
  });
}

/// Anything but a file handle -- a stale resource id, a plain object, the
/// `null` a closed `fs.File` used to pass -- is a javascript error, not a
/// panic.
#[test]
#[cfg_attr(miri, ignore)]
fn non_file_argument_is_a_javascript_error() {
  test_log_init();
  with_state(|ctx, _state| {
    let src = "const errors = [];
        const attempt = (f) => {
          try { f(); errors.push('no error'); } catch (e) { errors.push(String(e.message)); }
        };
        for (const file of [1, {}, null, undefined]) {
          attempt(() => __InternalRsvimGlobalObject.fs_read_sync(file, new ArrayBuffer(4)));
          attempt(() => __InternalRsvimGlobalObject.fs_write_sync(file, new ArrayBuffer(4)));
          attempt(() => __InternalRsvimGlobalObject.fs_read(file, new ArrayBuffer(4)));
          attempt(() => __InternalRsvimGlobalObject.fs_write(file, new ArrayBuffer(4)));
          attempt(() => __InternalRsvimGlobalObject.fs_close(file));
        }
        errors;";
    let errors: Vec<String> = ctx.eval(src).unwrap();
    assert_eq!(errors.len(), 20);
    for error in errors {
      assert!(error.contains("FileHandle"), "{error:?}");
    }
  });
}
