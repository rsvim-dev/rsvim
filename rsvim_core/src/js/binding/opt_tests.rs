use crate::buf::opt::*;
use crate::cli::CliOptions;
use crate::prelude::*;
use crate::tests::evloop::*;
use crate::tests::js::with_state;
use crate::tests::log::init as test_log_init;
use crate::ui::widget::window::opt::*;

#[test]
#[cfg_attr(miri, ignore)]
fn wrap_round_trips_through_the_binding() {
  test_log_init();
  with_state(|ctx, state| {
    let before: bool = ctx
      .eval("__InternalRsvimGlobalObject.opt_get_wrap()")
      .unwrap();
    assert_eq!(
      before,
      lock!(state.borrow().editor.tree.clone())
        .global_local_options()
        .wrap()
    );

    ctx
      .eval::<(), _>("__InternalRsvimGlobalObject.opt_set_wrap(true)")
      .unwrap();
    assert!(
      lock!(state.borrow().editor.tree.clone())
        .global_local_options()
        .wrap()
    );
    let after: bool = ctx
      .eval("__InternalRsvimGlobalObject.opt_get_wrap()")
      .unwrap();
    assert!(after);
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn tab_stop_coerces_a_number() {
  test_log_init();
  with_state(|ctx, state| {
    ctx
      .eval::<(), _>("__InternalRsvimGlobalObject.opt_set_tab_stop(6)")
      .unwrap();
    let value = lock!(state.borrow().editor.buffer_manager.clone())
      .global_local_options()
      .tab_stop();
    assert_eq!(value, 6);

    let back: i32 = ctx
      .eval("__InternalRsvimGlobalObject.opt_get_tab_stop()")
      .unwrap();
    assert_eq!(back, 6);
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_encoding_rejects_an_unknown_name() {
  test_log_init();
  with_state(|ctx, _state| {
    let result = ctx.eval::<(), _>(
      "__InternalRsvimGlobalObject.opt_set_file_encoding('not-an-encoding')",
    );
    // This panicked (`try_from(...).unwrap()`) before the QuickJS migration;
    // it now reports a range error instead, which is strictly better than
    // aborting the whole editor on a typo in a config file.
    assert!(result.is_err());
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_format_round_trips() {
  test_log_init();
  with_state(|ctx, state| {
    let format: String = ctx
      .eval("__InternalRsvimGlobalObject.opt_get_file_format()")
      .unwrap();
    assert_eq!(
      format,
      lock!(state.borrow().editor.buffer_manager.clone())
        .global_local_options()
        .file_format()
        .to_string()
    );
  });
}

#[cfg(test)]
mod tests_wrap {

  use super::*;
  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn test_wrap1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  const val1 = opt.wrap;
  opt.wrap = false;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let tree = lock!(event_loop.editor.tree);
      let global_local_options = tree.global_local_options();
      assert_eq!(global_local_options.wrap(), WRAP);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let tree = lock!(event_loop.editor.tree);
      let global_local_options = tree.global_local_options();
      assert!(!global_local_options.wrap());
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests_tab_stop {

  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  const v1 = opt.tabStop;
  opt.tabStop = 4;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.tab_stop(), TAB_STOP);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.tab_stop(), 4);

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      assert!(actual.trim().is_empty());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success2() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.tabStop = -1;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.tab_stop(), TAB_STOP);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.tab_stop(), 1);

      let contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      assert_eq!(n, 0);
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.tabStop = undefined;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.tab_stop(), TAB_STOP);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.tab_stop(), TAB_STOP);

      let mut contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      assert_eq!(n, 1);
      let actual = contents.message_history_mut().pop();
      assert!(actual.is_some());
      let actual = actual.unwrap();
      info!("actual:{:?}", actual);
      assert!(
        actual.contains(r####"opt.tabStop: value must be a number, got"####)
      );
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests_file_encoding {
  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  const v2 = opt.fileEncoding;
  opt.fileEncoding = "utf-8";
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.tab_stop(), TAB_STOP);
      assert_eq!(global_local_options.file_encoding(), FILE_ENCODING);
      assert_eq!(global_local_options.file_format(), FILE_FORMAT);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      use crate::buf::opt::FileEncodingOption;

      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(
        global_local_options.file_encoding(),
        FileEncodingOption::Utf8,
      );

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      assert!(actual.trim().is_empty());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.fileEncoding = "utf-16";
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.file_encoding(), FILE_ENCODING);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.file_encoding(), FILE_ENCODING);

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      let actual = actual.trim();
      info!("actual:{actual}");
      let expect = r####"opt.fileEncoding: value is invalid:"####;
      assert!(actual.contains(expect));
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests_file_format {
  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  const v3 = opt.fileFormat;
  opt.fileFormat = "mac";
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.tab_stop(), TAB_STOP);
      assert_eq!(global_local_options.file_encoding(), FILE_ENCODING);
      assert_eq!(global_local_options.file_format(), FILE_FORMAT);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      use crate::buf::opt::FileFormatOption;

      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.file_format(), FileFormatOption::Mac);

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      assert!(actual.trim().is_empty());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.fileFormat = "CRLF";
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.file_format(), FILE_FORMAT);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.file_format(), FILE_FORMAT);

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      let actual = actual.trim();
      info!("actual:{actual}");
      let expect = r####"opt.fileFormat: value is invalid:"####;
      assert!(actual.contains(expect));
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests_fix_end_of_line {
  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  const v3 = opt.fixEndOfLine;
  opt.fixEndOfLine = false;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.fix_end_of_line(), FIX_END_OF_LINE);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert!(!global_local_options.fix_end_of_line());

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      assert!(actual.trim().is_empty());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.fixEndOfLine = "LF";
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.fix_end_of_line(), FIX_END_OF_LINE);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert!(global_local_options.fix_end_of_line());

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      let actual = actual.trim();
      info!("actual:{actual}");
      let expect = r####"opt.fixEndOfLine: value must be a boolean"####;
      assert!(actual.contains(expect));
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests_expand_tab {
  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  const value = opt.expandTab;
  opt.expandTab = true;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.expand_tab(), EXPAND_TAB);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert!(global_local_options.expand_tab());

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      assert!(actual.trim().is_empty());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success2() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.expandTab = null;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.expand_tab(), EXPAND_TAB);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.expand_tab(), EXPAND_TAB);

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      let actual = actual.trim();
      info!("actual:{actual}");
      let expect = r####"opt.expandTab: value must be a boolean, got"####;
      assert!(actual.contains(expect));
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests_shift_width {
  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  const value = opt.shiftWidth;
  opt.shiftWidth = 4;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.shift_width(), SHIFT_WIDTH);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.shift_width(), 4);

      let contents = lock!(event_loop.editor.cmdline_text);
      let actual = contents.message().rope().to_string();
      assert!(actual.trim().is_empty());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success2() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.shiftWidth = 10000;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.shift_width(), SHIFT_WIDTH);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.shift_width(), 255);

      let contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      assert_eq!(n, 0);
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.shiftWidth = 1.123;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.shift_width(), SHIFT_WIDTH);
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.shift_width(), SHIFT_WIDTH);

      let mut contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      assert_eq!(n, 1);
      let actual = contents.message_history_mut().pop();
      assert!(actual.is_some());
      let actual = actual.unwrap();
      assert!(
        actual
          .contains(r####"opt.shiftWidth: value must be an integer, got"####)
      );
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests_syntax_parser_lib_path {
  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn success1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  const value = opt.syntaxParserLibPath;
  opt.syntaxParserLibPath = ".";
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let syntax_manager = lock!(event_loop.editor.syntax_manager);
      let lib_path = syntax_manager.treesitter_parser_lib_path();
      info!("parser_lib_path:{:?}", lib_path);
      // By default the parsers live in the event loop's config home.
      assert_eq!(
        lib_path,
        event_loop
          .path_config
          .config_home()
          .join(".tree-sitter-parsers")
      );
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let syntax_manager = lock!(event_loop.editor.syntax_manager);
      let lib_path = syntax_manager.treesitter_parser_lib_path();
      info!("parser_lib_path:{:?}", lib_path);
      assert_eq!(lib_path.to_string_lossy(), ".");
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::SleepFor(Duration::from_millis(30))];

    let src: &str = r#"
  import opt from "rsvim:opt";
  opt.syntaxParserLibPath = 1.123;
    "#;

    // Prepare $RSVIM_CONFIG/rsvim.js
    let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let syntax_manager = lock!(event_loop.editor.syntax_manager);
      let lib_path = syntax_manager.treesitter_parser_lib_path();
      info!("parser_lib_path:{:?}", lib_path);
      // By default the parsers live in the event loop's config home.
      assert_eq!(
        lib_path,
        event_loop
          .path_config
          .config_home()
          .join(".tree-sitter-parsers")
      );
    }

    event_loop.init()?;
    event_loop
      .run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let buffers = lock!(event_loop.editor.buffer_manager);
      let global_local_options = buffers.global_local_options();
      assert_eq!(global_local_options.shift_width(), SHIFT_WIDTH);

      let mut contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      assert_eq!(n, 1);
      let actual = contents.message_history_mut().pop();
      assert!(actual.is_some());
      let actual = actual.unwrap();
      assert!(actual.contains(
        r####"opt.syntaxParserLibPath: value must be a string, got"####
      ));
    }

    Ok(())
  }
}
