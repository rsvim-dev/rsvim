use crate::tests::js::make_js_runtime;
use crate::tests::log::init as test_log_init;
use rquickjs::CatchResultExt;

#[test]
#[cfg_attr(miri, ignore)]
fn emitter_owns_its_native_store() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    ctx
      .eval::<(), _>(
        r#"
      const internal = __InternalRsvimGlobalObject;
      const create = internal.events_create;
      const stores = new WeakMap();
      internal.events_create = owner => {
        const handle = create(owner);
        stores.set(owner, new WeakRef(handle));
        return handle;
      };

      const { EventEmitter } = Rsvim.events;
      class Bus extends EventEmitter {}
      let a = new EventEmitter();
      const b = new Bus();
      const first = stores.get(a), second = stores.get(b);
      "#,
      )
      .catch(&ctx)
      .unwrap();

    ctx.run_gc();
    assert!(ctx.eval::<bool, _>("first.deref() !== undefined").unwrap());
    assert!(
      ctx
        .eval::<bool, _>("first.deref() !== second.deref()")
        .unwrap()
    );

    ctx.eval::<(), _>("a = null").unwrap();
    ctx.run_gc();
    assert!(ctx.eval::<bool, _>("first.deref() === undefined").unwrap());
    assert!(ctx.eval::<bool, _>("second.deref() !== undefined").unwrap());
  });
}
