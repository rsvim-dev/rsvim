//! Editor process control.

use crate::chan;
use crate::chan::MasterMessage;
use crate::js::binding::set_function_to;
use crate::js::state;
use crate::prelude::*;
use rquickjs::Ctx;
use rquickjs::Object;
use rquickjs::Result as JsResult;

/// `process.exit(code)`.
pub fn exit<'js>(ctx: Ctx<'js>, exit_code: i32) -> JsResult<()> {
  trace!("exit: {:?}", exit_code);
  let state = state(&ctx)?;
  let master_tx = state.borrow().master_tx.clone();
  chan::send_to_master(
    master_tx,
    MasterMessage::ExitReq(chan::ExitReq { exit_code }),
  );
  Ok(())
}

/// Installs `process_exit` on `internal`.
pub fn install<'js>(ctx: &Ctx<'js>, internal: &Object<'js>) -> JsResult<()> {
  set_function_to(ctx, internal, "process_exit", exit)
}
