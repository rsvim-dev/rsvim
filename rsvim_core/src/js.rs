//! JavaScript runtime.
//!
//! The engine is QuickJS-ng, driven through [`rquickjs`]. The rest of the crate
//! uses [`JsRuntime`], [`JsState`] and the submodules below without naming the
//! engine.
//!
//! The engine is a *synchronous object*, [`JsRuntime`], and the event loop is the
//! only scheduler:
//!
//! - Nothing runs javascript except [`JsRuntime::enter`]. It runs the call, drains
//!   the microtask queue, reports unhandled rejections once, and marks the
//!   editor dirty -- so these rules live in one function instead of at every
//!   call site. In order: the call runs; the job queue (microtasks,
//!   promise reactions) is drained, so a callback's microtasks run before the
//!   next callback starts -- two timers due at the same instant produce
//!   `t1, m1, t2`, like Node, Deno and browsers; unhandled promise rejections
//!   are reported, once each, *after* the drain, so a `catch` attached in the
//!   same turn cancels the report; and the runtime is marked dirty, because
//!   javascript may have changed the editor.
//! - An asynchronous binding does not give the engine a future. It creates a
//!   promise and runs the work as a plain tokio task; the result comes back as
//!   a message on the channel the editor already listens on, and the loop
//!   settles the promise. See [`ops`].
//! - Timers are a table the loop waits on, not futures. See [`timers`].
//! - QuickJS walks the module graph itself. [`rquickjs::Module::declare`] calls
//!   the resolvers and loaders in [`module`] for every `import`.
//!
//! The engine never schedules anything by itself. Asynchronous work is a tokio
//! task that reports back through [`ops`], and timers live in a table the event
//! loop waits on ([`JsRuntime::poll_timer`]). That is why the loop can see
//! everything javascript does: there is no scheduler inside the engine to make
//! progress behind its back.
//!
//! [`JsState`] is the state only javascript callbacks can reach. Same rule as
//! any engine embedding: only state that a binding can, and only can, reach
//! belongs here. `Evloop`-level fields are forbidden, because a binding never
//! sees `Evloop`. Asynchronous work is not there: it goes through the operation
//! table ([`ops::op_table`]), which also owns the task trackers.
//!
//! References:
//! - QuickJS-ng: <https://github.com/quickjs-ng/quickjs>.
//! - rquickjs: <https://github.com/DelSkayn/rquickjs>.
//! - Roll your own JavaScript runtime: <https://deno.com/blog/roll-your-own-javascript-runtime>.
//! - A hobby runtime for javascript/typescript: <https://github.com/aalykiot/dune>.

pub mod binding;
pub mod cmdline;
pub mod command;
pub mod converter;
pub mod err;
pub mod ids;
pub mod module;
pub mod ops;
pub mod resource;
pub mod timers;
use crate::chan::JsMessage;
use crate::chan::MasterMessage;
use crate::evloop::Editor;
use crate::evloop::path_cfg::PathConfig;
use crate::js::err::JsError;
use crate::js::err::report_js_error;
use crate::js::module::CoreLoader;
use crate::js::module::CoreResolver;
use crate::js::module::ModuleLoader;
use crate::js::ops::Completion;
use crate::js::ops::OpTable;
use crate::js::ops::OpTableHandle;
use crate::js::ops::PendingOp;
use crate::js::timers::DueTimer;
use crate::prelude::*;
pub use ids::TaskId;
pub use ids::TimerId;
use rquickjs::Context;
use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::JsLifetime;
use rquickjs::Persistent;
use rquickjs::Promise;
use rquickjs::Result as JsResult;
use rquickjs::Runtime;
use rquickjs::Value;
use rquickjs::context::EvalOptions;
use std::cell::RefCell;
use std::rc::Rc;
use std::task::Poll;
use tokio::sync::mpsc::UnboundedSender;
use tokio_util::task::TaskTracker;

#[cfg(test)]
mod binding_tests;
#[cfg(test)]
mod cmdline_tests;
#[cfg(test)]
mod command_tests;
#[cfg(test)]
mod converter_tests;

/// Get the bundled QuickJS-ng engine version string (e.g. `0.16.2`).
pub fn quickjs_version() -> &'static str {
  unsafe {
    let ptr = rquickjs::qjs::JS_GetVersion();
    if ptr.is_null() {
      "unknown"
    } else {
      std::ffi::CStr::from_ptr(ptr).to_str().unwrap_or("unknown")
    }
  }
}

/// Runtime options.
#[derive(Debug, Default, Clone)]
pub struct JsRuntimeOptions {
  /// The main entry point for the program.
  pub root: Option<String>,
  /// Indicates if we're running JavaScript tests.
  pub test_mode: bool,
}

/// The state only javascript callbacks can reach.
///
/// Same rule as any engine embedding: only state that a binding can and only
/// can reach belongs here. `Evloop`-level fields are forbidden, because a
/// binding never sees `Evloop`.
///
/// Asynchronous work is not here: it goes through the operation table
/// ([`crate::js::ops::op_table`]), which also owns the task trackers.
#[derive(Debug, rsvim_macro::RcRefCellPtr)]
pub struct JsState {
  /// Runtime options.
  pub options: JsRuntimeOptions,
  /// Data access for rsvim.
  pub master_tx: UnboundedSender<MasterMessage>,
  /// Editor's shared data (the same `Arc`s as `Evloop::editor`).
  pub editor: Editor,
}

// The state holds no `'js` types, so its lifetime is trivially unchanged.
unsafe impl<'js> JsLifetime<'js> for JsState {
  type Changed<'to> = JsState;
}

/// Resolves the state stored as context userdata.
///
/// The `UserDataGuard` must not outlive the expression: `store_userdata`
/// refuses to run while any guard is alive, so the `Rc` is cloned out and the
/// guard dropped immediately.
pub fn get_state<'js>(ctx: &Ctx<'js>) -> Option<JsStateRc> {
  ctx.userdata::<JsStateRc>().map(|g| (*g).clone())
}

/// The state of the runtime `ctx` belongs to.
///
/// Raises a javascript error if the bindings were installed on a context that
/// never got one, which is what every binding wants to do about it.
pub fn state<'js>(ctx: &Ctx<'js>) -> JsResult<JsStateRc> {
  get_state(ctx).ok_or_else(|| {
    rquickjs::Exception::throw_message(ctx, "js state is not initialised")
  })
}

/// Installs `state` as the context's userdata.
pub fn set_state<'js>(ctx: &Ctx<'js>, state: JsStateRc) -> JsResult<()> {
  ctx.store_userdata(state)?;
  Ok(())
}

/// Lifts a `rquickjs` error into an [`IoErr`].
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

/// A rejected promise that nobody was listening to, yet.
///
/// Only the two values are kept. Turning the reason into a report is work, and
/// most rejections are handled a moment later, so it is done in
/// [`JsRuntime::flush_rejections`], for the ones that are still here.
struct Rejection {
  /// Identity, so a handler attached later can cancel the report.
  promise: Persistent<Value<'static>>,
  reason: Persistent<Value<'static>>,
}

/// The rejections nobody has handled so far.
#[derive(Default)]
struct Rejections(RefCell<Vec<Rejection>>);

impl Rejections {
  fn record<'js>(
    &self,
    ctx: &Ctx<'js>,
    promise: Value<'js>,
    reason: Value<'js>,
  ) {
    self.0.borrow_mut().push(Rejection {
      promise: Persistent::save(ctx, promise),
      reason: Persistent::save(ctx, reason),
    });
  }

  /// Stops tracking `promise`: somebody handled it, or reports it themselves.
  fn forget<'js>(&self, ctx: &Ctx<'js>, promise: &Value<'js>) {
    self.0.borrow_mut().retain(|r| {
      r.promise
        .clone()
        .restore(ctx)
        .map(|saved| saved != *promise)
        .unwrap_or(true)
    });
  }

  fn take(&self) -> Vec<Rejection> {
    std::mem::take(&mut *self.0.borrow_mut())
  }

  fn clear(&self) {
    self.0.borrow_mut().clear();
  }
}

/// The javascript runtime, its context, and the tables that hang off them.
pub struct JsRuntime {
  context: Context,
  module_loader: ModuleLoader,
  state: JsStateRc,
  editor: Editor,
  ops: Rc<OpTable>,
  rejections: Rc<Rejections>,
  dirty: bool,
}

impl JsRuntime {
  /// Builds the engine: one runtime, one context, one state.
  ///
  /// `jsrt_tx` is where finished operations are reported; `blocked` and
  /// `detached` are the trackers the event loop waits on / closes on exit.
  pub fn new(
    options: JsRuntimeOptions,
    master_tx: UnboundedSender<MasterMessage>,
    jsrt_tx: UnboundedSender<JsMessage>,
    editor: Editor,
    path_config: &PathConfig,
    blocked: TaskTracker,
    detached: TaskTracker,
  ) -> IoResult<Self> {
    let quickjs_runtime = Runtime::new().map_err(to_io_error)?;
    let context = Context::full(&quickjs_runtime).map_err(to_io_error)?;

    // The engine walks the import graph itself; these two callbacks are how it
    // asks for a specifier to be resolved and for the source behind it.
    // The built-in `rsvim:*` modules are tried first, then the filesystem.
    let module_loader = ModuleLoader::new(path_config);
    quickjs_runtime.set_loader(
      (CoreResolver, module_loader.clone()),
      (CoreLoader, module_loader.clone()),
    );

    let state = JsState::to_rc(JsState {
      options,
      master_tx,
      editor: editor.clone(),
    });
    let ops = Rc::new(OpTable::new(jsrt_tx, blocked, detached));
    let rejections: Rc<Rejections> = Rc::default();

    // QuickJS reports a rejection twice when somebody handles it late: first with
    // `handled == false` when it is rejected with no handler, then with `true`
    // when a handler is attached. So the tracker only keeps a record, and
    // [`JsRuntime::flush_rejections`] reports whatever is still on it once the job
    // queue has been drained.
    quickjs_runtime.set_host_promise_rejection_tracker(Some(Box::new({
      let rejections = rejections.clone();
      move |ctx, promise, reason, handled| {
        if handled {
          rejections.forget(&ctx, &promise);
        } else {
          rejections.record(&ctx, promise, reason);
        }
      }
    })));

    let mut runtime = Self {
      context,
      module_loader,
      state: state.clone(),
      editor,
      ops: ops.clone(),
      rejections,
      dirty: false,
    };

    // Bootstrapping is a javascript entry like any other: the web globals and the
    // `Rsvim` global object are modules, and they can leave jobs behind.
    runtime
      .enter(|ctx| -> rquickjs::Result<()> {
        set_state(&ctx, state)?;
        ctx
          .store_userdata(OpTableHandle(ops))
          .map_err(|_| Exception::throw_message(&ctx, "op table is taken"))?;
        binding::install_bindings(&ctx)?;
        binding::install_web_globals(&ctx)?;
        binding::install_rsvim_global(&ctx)?;
        Ok(())
      })
      .map_err(to_io_error)?;
    runtime.dirty = false;
    Ok(runtime)
  }

  /// The state stored in the context.
  pub fn state(&self) -> &JsStateRc {
    &self.state
  }

  /// The in-flight operations and armed timers.
  pub fn ops(&self) -> &Rc<OpTable> {
    &self.ops
  }

  /// Whether javascript ran since the last call, i.e. whether the editor may
  /// have changed and the terminal needs a repaint.
  pub fn take_dirty(&mut self) -> bool {
    std::mem::take(&mut self.dirty)
  }

  /// **The** entrance to javascript.
  ///
  /// Runs `f`, drains the job queue, reports the rejections nobody handled, and
  /// marks the runtime dirty. See the module documentation for why each of those
  /// belongs here and not at the call sites.
  pub fn enter<R>(&mut self, f: impl for<'js> FnOnce(Ctx<'js>) -> R) -> R {
    let result = self.context.with(f);
    self.drain_jobs();
    self.flush_rejections();
    self.dirty = true;
    result
  }

  /// Reads the file `filename` and evaluates it as an ES module.
  ///
  /// QuickJS resolves the import graph while declaring the module. The loader
  /// adds `import.meta` before evaluation.
  ///
  /// A module parked on a top-level await leaves its promise pending forever;
  /// that is not an error, it is the "still waiting" case the caller has to live
  /// with (rquickjs reports it as [`rquickjs::Error::WouldBlock`]).
  pub fn execute_module(&mut self, filename: &str) -> TheResult<()> {
    let source = std::fs::read_to_string(filename)
      .map_err(|e| TheErr::LoadModuleFailed(filename.to_string(), e))?;

    let rejections = self.rejections.clone();
    let module_loader = self.module_loader.clone();
    self.enter(|ctx| -> TheResult<()> {
      let module = module_loader
        .declare(&ctx, filename, source)
        .map_err(|e| JsError::from_error(&ctx, e))?;
      let (_, promise) =
        module.eval().map_err(|e| JsError::from_error(&ctx, e))?;
      finish_top_level(&ctx, &rejections, promise)
    })
  }

  /// Evaluates `source` as a global script, with top-level await.
  ///
  /// Unlike [`execute_module`](Self::execute_module), the source cannot use
  /// static `import` or `import.meta`, only dynamic `import()`, which resolves
  /// relative specifiers from the current working directory (see
  /// [`FsResolver`](crate::js::module::FsResolver)). The script has no
  /// filename, error reports name it with rquickjs' default
  /// [`EVAL_SCRIPT_NAME`](crate::js::module::fs_loader::EVAL_SCRIPT_NAME).
  ///
  /// The same top-level await rule applies: a pending promise is not an error.
  pub fn execute_script(&mut self, source: &str) -> TheResult<()> {
    let rejections = self.rejections.clone();
    self.enter(|ctx| -> TheResult<()> {
      let mut options = EvalOptions::default();
      options.promise = true;
      let promise = ctx
        .eval_with_options::<Promise, _>(source, options)
        .map_err(|e| JsError::from_error(&ctx, e))?;
      finish_top_level(&ctx, &rejections, promise)
    })
  }

  /// Settles the promise of a finished operation.
  pub fn complete(&mut self, completion: Completion) {
    let id = completion.id;
    let Some(PendingOp {
      resolve,
      reject,
      aux,
      reply,
      ..
    }) = self.ops.take(id)
    else {
      // The operation was dropped (cleared on the way out): nobody is waiting.
      trace!("|complete| op {:?} is gone", id);
      return;
    };
    let result = completion.result;

    self.enter(move |ctx| {
      let aux = aux.and_then(|saved| saved.restore(&ctx).ok());
      let (settle, value) = match reply(&ctx, aux, result) {
        Ok(value) => (resolve, value),
        Err(e) => (reject, rejection_value(&ctx, e)),
      };
      if let Ok(settle) = settle.restore(&ctx)
        && settle.call::<_, ()>((value,)).is_err()
      {
        ctx.catch();
      }
    });
  }

  /// Waits for the earliest armed timer, see [`crate::js::timers::Timers`].
  ///
  /// `Ready(None)` means no timer is armed.
  pub fn poll_timer(
    &self,
    cx: &mut std::task::Context<'_>,
  ) -> Poll<Option<DueTimer>> {
    self.ops.timers.borrow_mut().poll_due(cx)
  }

  /// Takes the earliest timer if it is due right now, without waiting.
  pub fn pop_due_timer(&self) -> Option<DueTimer> {
    self.ops.timers.borrow_mut().pop_due(Instant::now())
  }

  /// Runs the callback of a timer that came due.
  pub fn run_timer(&mut self, timer: DueTimer) {
    trace!("|run_timer| timer_id:{:?}", timer.id);
    self.enter(move |ctx| {
      let Ok(callback) = timer.callback.restore(&ctx) else {
        return;
      };
      if callback.call::<_, ()>(()).is_ok() {
        return;
      }
      if let Some(err) = capture_exception(&ctx)
        && let Some(state) = get_state(&ctx)
      {
        report_js_error(&state.borrow().editor, err);
      }
    });
  }

  /// Runs queued jobs until the queue is empty.
  ///
  /// This is the checkpoint. [`Ctx::drain_jobs`] stops at the first job that
  /// throws and returns its exception as a [`rquickjs::JobError`], which
  /// [`JobError::into_value`] turns back into a JS value for reporting. The
  /// drain then resumes, so a failing job does not hide the ones queued behind
  /// it. If the exception can no longer be retrieved, the retrieval error is
  /// reported instead, so a failing job is never silently dropped.
  fn drain_jobs(&mut self) {
    self.context.with(|ctx| {
      while let Err(job_error) = ctx.drain_jobs() {
        let err = match job_error.into_value(&ctx) {
          Ok(value) => JsError::from_js_value(&ctx, value),
          Err(error) => JsError::from_js_error(error),
        };
        report_js_error(&self.editor, err);
      }
    });
  }

  /// Reports the rejections that are still unhandled, once each.
  fn flush_rejections(&mut self) {
    let unhandled = self.rejections.take();
    if unhandled.is_empty() {
      return;
    }
    let reports: Vec<String> = self.context.with(|ctx| {
      unhandled
        .iter()
        .filter_map(|r| r.reason.clone().restore(&ctx).ok())
        .map(|reason| JsError::from_js_value(&ctx, reason).to_report(true))
        .collect()
    });
    for report in reports {
      crate::js::cmdline::send_cmdline_message(&self.editor, report);
    }
  }
}

/// What a promise is rejected with when building its value failed.
fn rejection_value<'js>(ctx: &Ctx<'js>, error: rquickjs::Error) -> Value<'js> {
  if !matches!(error, rquickjs::Error::Exception) {
    let _ = Exception::throw_message(ctx, &error.to_string());
  }
  ctx.catch()
}

/// Drives the promise of a top-level module or script evaluation.
fn finish_top_level<'js>(
  ctx: &Ctx<'js>,
  rejections: &Rejections,
  promise: Promise<'js>,
) -> TheResult<()> {
  match promise.finish::<()>() {
    Ok(()) => Ok(()),
    // The code is parked on a top-level await: not an error, just a promise
    // that will never settle.
    Err(rquickjs::Error::WouldBlock) => Ok(()),
    Err(e) => {
      // The caller reports this failure, so the rejection the failed code left
      // on the tracker would report it a second time.
      rejections.forget(ctx, &promise.into_value());
      Err(JsError::from_error(ctx, e).into())
    }
  }
}

impl Drop for JsRuntime {
  /// Ties the cleanup to ownership instead of to a code path.
  ///
  /// Every `Persistent` handle has to die before the runtime does, otherwise
  /// QuickJS aborts the process in `JS_FreeRuntime`. The handles live in three
  /// places -- the operation/timer tables, the rejection list, and the registered
  /// `:Ex` commands -- and none of them is reachable through a field the
  /// compiler could order for us, so this does it explicitly. It runs on every
  /// path out, including the early `?` returns that skip an orderly shutdown.
  fn drop(&mut self) {
    self.ops.clear();
    self.rejections.clear();
    lock!(self.editor.command_manager).clear();
  }
}
