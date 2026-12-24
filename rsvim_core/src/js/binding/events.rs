//! Native state for `Rsvim.events.EventEmitter`.

use crate::js::binding::set_function_to;
use rquickjs::Atom;
use rquickjs::Class;
use rquickjs::Ctx;
use rquickjs::Function;
use rquickjs::JsLifetime;
use rquickjs::Object;
use rquickjs::Result as JsResult;
use rquickjs::class::Trace;

#[derive(Trace, JsLifetime)]
struct Slot<'js> {
  name: Atom<'js>,
  listeners: Vec<Function<'js>>,
}

/// Tracing the owner lets QuickJS collect the cycle through `#handle`.
#[derive(Trace, JsLifetime)]
#[rquickjs::class]
struct Store<'js> {
  owner: Object<'js>,
  slots: Vec<Slot<'js>>,
}

fn create<'js>(
  ctx: Ctx<'js>,
  owner: Object<'js>,
) -> JsResult<Class<'js, Store<'js>>> {
  Class::instance(
    ctx,
    Store {
      owner,
      slots: Vec::new(),
    },
  )
}

/// Installs `events_create` on `internal`.
pub fn install<'js>(ctx: &Ctx<'js>, internal: &Object<'js>) -> JsResult<()> {
  set_function_to(ctx, internal, "events_create", create)
}
