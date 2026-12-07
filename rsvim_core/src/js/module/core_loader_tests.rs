use crate::js::CORE_MODULES;
use crate::js::module::CoreLoader;
use crate::js::module::CoreResolver;
use crate::tests::log::init as test_log_init;
use rquickjs::Context;
use rquickjs::Runtime;
use rquickjs::loader::Loader;

#[test]
#[cfg_attr(miri, ignore)]
fn core_modules_resolve_and_load() {
  test_log_init();
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  rt.set_loader(CoreResolver, CoreLoader);
  ctx.with(|ctx| {
    let declared = CoreLoader.load(&ctx, "rsvim:cmd", None).unwrap();
    let (evaluated, promise) = declared.eval().unwrap();
    drop(evaluated);
    promise.finish::<()>().unwrap();
    // A module that is not in `CORE_MODULES` must be rejected, not silently
    // turned into an empty module.
    assert!(CoreLoader.load(&ctx, "rsvim:nope", None).is_err());
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn every_core_module_parses() {
  test_log_init();
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  rt.set_loader(CoreResolver, CoreLoader);
  ctx.with(|ctx| {
    for name in CORE_MODULES.keys() {
      let declared = CoreLoader
        .load(&ctx, name, None)
        .unwrap_or_else(|e| panic!("{name} failed to load: {e:?}"));
      // A syntax error would have surfaced in `declare` already. A throw from
      // the top-level statements does not fail `eval`, it rejects the returned
      // promise, so finishing the promise is what reports it.
      let (_, promise) = declared.eval().unwrap();
      promise
        .finish::<()>()
        .unwrap_or_else(|e| panic!("{name} failed to evaluate: {e:?}"));
    }
  });
}
