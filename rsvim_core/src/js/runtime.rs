//! The kernel and the `get_state` lookup.
//!
//! The runtime itself -- the engine, its context, the tables around them -- is
//! [`crate::js::JsHost`].

use crate::chan::MasterMessage;
use crate::evloop::Editor;
use crate::js::err::JsError;
use crate::prelude::*;
use rquickjs::Ctx;
use rquickjs::JsLifetime;
use rquickjs::Result as JsResult;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;

/// The state only javascript callbacks can reach.
///
/// Same rule as any engine embedding: only state that a binding can and only
/// can reach belongs here. `Rsvim`-level fields are forbidden, because a
/// binding never sees `Rsvim`.
///
/// Asynchronous work is not here: it goes through the operation table
/// ([`crate::js::ops::op_table`]), which also owns the task trackers.
#[derive(Debug, rsvim_macro::RcRefCellPtr)]
pub struct JsKernel {
  /// Runtime options.
  pub options: JsRuntimeOptions,
  /// Data access for rsvim.
  pub master_tx: UnboundedSender<MasterMessage>,
  /// Editor's shared data (the same `Arc`s as `Rsvim::editor`).
  pub editor: Editor,
}

// The kernel holds no `'js` types, so its lifetime is trivially unchanged.
unsafe impl<'js> JsLifetime<'js> for JsKernel {
  type Changed<'to> = JsKernel;
}

/// Runtime options.
#[derive(Debug, Default, Clone)]
pub struct JsRuntimeOptions {
  /// The main entry point for the program.
  pub root: Option<String>,
  /// Indicates if we're running JavaScript tests.
  pub test_mode: bool,
  /// How long one entry into javascript may run, `None` for no limit.
  ///
  /// This is the watchdog for synchronous runaways (`while (true) {}`): when the
  /// time is up the interpreter raises an exception javascript cannot catch, the
  /// callback is aborted, and the error is reported. It does not preempt native
  /// calls that block, and it does not roll back what the callback already did.
  ///
  /// Off by default: without it a runaway script freezes the editor, which is
  /// the behaviour `evloop-plan-v2.md` decided to accept. See
  /// `evloop-quickjs-plan-claude.md` §8.6 for the trade-off.
  pub exec_timeout: Option<Duration>,
}

/// Resolves the kernel stored as context userdata.
///
/// The `UserDataGuard` must not outlive the expression: `store_userdata`
/// refuses to run while any guard is alive, so the `Rc` is cloned out and the
/// guard dropped immediately.
pub fn get_state<'js>(ctx: &Ctx<'js>) -> Option<JsKernelRc> {
  ctx.userdata::<JsKernelRc>().map(|g| (*g).clone())
}

/// The kernel of the runtime `ctx` belongs to.
///
/// Raises a javascript error if the bindings were installed on a context that
/// never got one, which is what every binding wants to do about it.
pub fn kernel<'js>(ctx: &Ctx<'js>) -> JsResult<JsKernelRc> {
  get_state(ctx).ok_or_else(|| {
    rquickjs::Exception::throw_message(ctx, "js kernel is not initialised")
  })
}

/// Installs `kernel` as the context's userdata.
pub fn set_state<'js>(ctx: &Ctx<'js>, kernel: JsKernelRc) -> JsResult<()> {
  ctx.store_userdata(kernel)?;
  Ok(())
}

/// Lifts a `rquickjs` error into the crate's error type.
pub fn to_io_error(error: rquickjs::Error) -> IoErr {
  IoErr::other(error.to_string())
}

/// Turns a javascript exception into [`JsError`] so it can be reported.
pub fn capture_exception<'js>(ctx: &Ctx<'js>) -> Option<JsError> {
  if !ctx.has_exception() {
    return None;
  }
  let value = ctx.catch();
  let error = JsError::from_js_value(ctx, value);
  ctx.catch();
  Some(error)
}
