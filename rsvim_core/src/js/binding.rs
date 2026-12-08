//! Js runtime bindings.
//!
//! A context is created, one internal object (`__InternalRsvimGlobalObject`) is
//! hung off the global, and every built-in function is a plain function on that
//! object. The javascript modules in `rsvim_core/js/*.min.js` never touch
//! anything else.

pub mod buf;
pub mod cmd;
pub mod fs;
pub mod fs_async;
pub mod global;
pub mod opt;
pub mod process;
pub mod process_async;
pub mod syn;
pub mod timer;
use rquickjs::Ctx;
use rquickjs::Function;
use rquickjs::Module;
use rquickjs::Object;
use rquickjs::Result as JsResult;
use rquickjs::function::IntoJsFunc;

#[cfg(test)]
mod buf_tests;
#[cfg(test)]
mod cmd_tests;
#[cfg(test)]
mod fs_async_tests;
#[cfg(test)]
mod fs_tests;
#[cfg(test)]
mod global_tests;
#[cfg(test)]
mod opt_tests;
#[cfg(test)]
mod process_async_tests;
#[cfg(test)]
mod process_tests;
#[cfg(test)]
mod syn_tests;
#[cfg(test)]
mod timer_tests;

/// The name of the object every js-callable built-in hangs off.
///
/// `rsvim_core/js/*.min.js` call `__InternalRsvimGlobalObject.cmd_echo(...)`
/// and friends, so the name has to match what those sources expect.
pub const INTERNAL_OBJECT_NAME: &str = "__InternalRsvimGlobalObject";

/// Registers `f` as a function named `name` on `target`.
///
/// `P` is spelled out rather than defaulted because it is the parameter list
/// `F` implements [`IntoJsFunc`] for; leaving it to inference would make the
/// call site unnameable whenever `F` is a closure over borrowed state.
pub fn set_function_to<'js, F, P>(
  ctx: &Ctx<'js>,
  target: &Object<'js>,
  name: &str,
  f: F,
) -> JsResult<()>
where
  F: IntoJsFunc<'js, P> + 'js,
  P: 'js,
{
  let func = Function::new(ctx.clone(), f)?;
  target.set(name, func)?;
  Ok(())
}

/// Creates the object the built-in functions live on and returns it.
pub fn create_internal_object<'js>(ctx: &Ctx<'js>) -> JsResult<Object<'js>> {
  let global = ctx.globals();
  let object = Object::new(ctx.clone())?;
  global.set(INTERNAL_OBJECT_NAME, object.clone())?;
  Ok(object)
}

/// Installs every js-callable built-in on a fresh context.
///
/// It does not create the context (the caller already has one), it only fills
/// it in. Callers are expected to run it exactly once per context.
pub fn install_bindings<'js>(ctx: &Ctx<'js>) -> JsResult<()> {
  let internal = create_internal_object(ctx)?;
  buf::install(ctx, &internal)?;
  cmd::install(ctx, &internal)?;
  fs::install(ctx, &internal)?;
  fs_async::install(ctx, &internal)?;
  global::install(ctx, &internal)?;
  opt::install(ctx, &internal)?;
  process::install(ctx, &internal)?;
  process_async::install(ctx, &internal)?;
  syn::install(ctx, &internal)?;
  timer::install(ctx, &internal)?;
  Ok(())
}

/// Loads the bootstrap module that installs `setTimeout`, `TextEncoder` and the
/// rest of the web-shaped globals.
///
/// QuickJS walks the dependency graph through the loader, so this only has to
/// evaluate the entry module and drive the promise it returns.
pub fn install_web_globals<'js>(ctx: &Ctx<'js>) -> JsResult<()> {
  let promise = Module::evaluate(
    ctx.clone(),
    "00__web.js",
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/js/00__web.min.js")),
  )?;
  promise.finish::<()>()?;
  Ok(())
}

/// Loads the bootstrap module that installs the `Rsvim` global object, which
/// contains all the editor APIs: `Rsvim.buf`, `Rsvim.cmd`, `Rsvim.fs`,
/// `Rsvim.opt`, `Rsvim.process` and `Rsvim.syn`.
///
/// The module is self-contained (`rollup` inlines everything it imports), so
/// it needs no module loader.
pub fn install_rsvim_global<'js>(ctx: &Ctx<'js>) -> JsResult<()> {
  let promise = Module::evaluate(
    ctx.clone(),
    "01__rsvim.js",
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/js/01__rsvim.min.js")),
  )?;
  promise.finish::<()>()?;
  Ok(())
}
