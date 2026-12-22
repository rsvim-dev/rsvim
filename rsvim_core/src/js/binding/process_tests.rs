use crate::chan::MasterMessage;
use crate::cli::CliOptions;
use crate::prelude::*;
use crate::tests::evloop::*;
use crate::tests::js::make_js_runtime;
use crate::tests::log::init as test_log_init;

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_exit1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![MockOperation::WaitIdle];

  let src: &str = r#"
  const process = Rsvim.process;
  setTimeout(() => {
    process.exit();
  }, 1);
    "#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  // Before running
  {}

  event_loop.init()?;
  let exit_code = event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    assert_eq!(exit_code, 0);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_exit2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;
  let mocked_ops = vec![MockOperation::WaitIdle];

  let src: &str = r#"
  const process = Rsvim.process;
  setTimeout(() => {
    process.exit(-1);
  }, 1);
    "#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  // Before running
  {}

  event_loop.init()?;
  let exit_code = event_loop
    ._run_mock_operations(MockOperationReader::new(mocked_ops))
    .await?;
  event_loop.shutdown()?;

  // After running
  {
    assert_eq!(exit_code, -1);
  }

  Ok(())
}

#[test]
#[cfg_attr(miri, ignore)]
fn exit_sends_an_exit_request() {
  test_log_init();
  let mut js = make_js_runtime();
  js.run("__InternalRsvimGlobalObject.process_exit(7)");
  match js.master_rx.try_recv() {
    Ok(MasterMessage::ExitReq(req)) => assert_eq!(req.exit_code, 7),
    other => panic!("expected an ExitReq, got {:?}", other),
  }
}
