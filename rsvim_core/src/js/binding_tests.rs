use crate::js::binding::create_internal_object;
use crate::js::binding::install_web_globals;
use crate::js::binding::set_function_to;
use crate::js::loader::CoreLoader;
use crate::js::loader::CoreResolver;
use crate::tests::log::init as test_log_init;
use rquickjs::Context;
use rquickjs::Runtime;

#[test]
#[cfg_attr(miri, ignore)]
fn web_globals_install() {
  test_log_init();
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  rt.set_loader(CoreResolver, CoreLoader);
  ctx.with(|ctx| {
    install_web_globals(&ctx).unwrap();
    // The bootstrap is what makes these globals exist at all; without it the
    // `rsvim:*` modules would call into thin air.
    let kind: String = ctx.eval("typeof globalThis.setTimeout").unwrap();
    assert_eq!(kind, "function");
    let kind: String = ctx.eval("typeof globalThis.TextEncoder").unwrap();
    assert_eq!(kind, "function");
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn internal_object_is_reachable_from_javascript() {
  test_log_init();
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  ctx.with(|ctx| {
    let internal = create_internal_object(&ctx).unwrap();
    set_function_to(&ctx, &internal, "answer", || 42i32).unwrap();
    let answer: i32 = ctx.eval("__InternalRsvimGlobalObject.answer()").unwrap();
    assert_eq!(answer, 42);
  });
}
