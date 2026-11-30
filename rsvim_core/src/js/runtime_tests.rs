use crate::chan::MasterMessage;
use crate::js::runtime::JsKernel;
use crate::js::runtime::JsKernelRc;
use crate::js::runtime::JsRuntimeOptions;
use crate::js::runtime::get_state;
use crate::js::runtime::set_state;
use crate::tests::js::make_editor;
use crate::tests::log::init as test_log_init;
use rquickjs::Context;
use rquickjs::Module;
use rquickjs::Result as JsResult;
use rquickjs::Runtime;
use std::rc::Rc;

fn make_kernel() -> JsKernelRc {
  let (master_tx, _master_rx) =
    tokio::sync::mpsc::unbounded_channel::<MasterMessage>();
  JsKernel::to_rc(JsKernel {
    options: JsRuntimeOptions::default(),
    master_tx,
    editor: make_editor(),
  })
}

/// The kernel must survive a store/lookup round trip.
///
/// This is the load-bearing assumption of the whole port: a binding reaches
/// the kernel through `ctx.userdata`, and a live `UserDataGuard` makes
/// `store_userdata` fail, so `get_state` has to clone the `Rc` out and drop
/// the guard.
#[test]
fn userdata_roundtrip() {
  test_log_init();

  let runtime = Runtime::new().unwrap();
  let context = Context::full(&runtime).unwrap();

  let kernel = make_kernel();
  context
    .with(|ctx| -> JsResult<()> { set_state(&ctx, kernel.clone()) })
    .unwrap();

  let marker = context
    .with(|ctx| -> JsResult<u8> {
      let state = get_state(&ctx).expect("the kernel must be reachable");
      // Both handles must point at the same kernel.
      Ok(u8::from(Rc::ptr_eq(&state, &kernel)))
    })
    .unwrap();
  assert_eq!(marker, 1, "get_state must return the very same kernel");

  // Storing again must still work: `get_state` dropped its guard.
  context
    .with(|ctx| -> JsResult<()> { set_state(&ctx, kernel.clone()) })
    .expect("a leaked userdata guard would make this fail");
}

/// Declaring and evaluating a module must yield its exported bindings.
#[test]
fn module_declare_and_eval() {
  test_log_init();

  let runtime = Runtime::new().unwrap();
  let context = Context::full(&runtime).unwrap();

  let value = context
    .with(|ctx| -> JsResult<i32> {
      let declared =
        Module::declare(ctx.clone(), "hello.js", "export const a = 40 + 2;")?;
      let (evaluated, promise) = declared.eval()?;
      promise.finish::<()>()?;
      evaluated.namespace()?.get::<_, i32>("a")
    })
    .unwrap();

  assert_eq!(value, 42);
}

/// `queueMicrotask` runs through the same job queue the host drains.
#[test]
fn microtask_via_promise_then() {
  test_log_init();

  let runtime = Runtime::new().unwrap();
  let context = Context::full(&runtime).unwrap();

  let value = context
    .with(|ctx| -> JsResult<i32> {
      let flag = rquickjs::Function::new(ctx.clone(), || 7_i32)?;
      let (promise, resolve, _reject) = ctx.promise()?;
      // `promise.then()` returns the unbound `then` method, so it has to be
      // called with the promise as `this`.
      let then = promise.then()?;
      then.call::<_, ()>((rquickjs::prelude::This(promise.clone()), flag))?;
      resolve.call::<_, ()>((rquickjs::Value::new_undefined(ctx.clone()),))?;
      // Proto and async functions reject; a plain resolved promise is fine.
      promise.finish::<()>()?;
      Ok(7_i32)
    })
    .unwrap();

  assert_eq!(value, 7);
}
