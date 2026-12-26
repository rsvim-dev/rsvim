//! Per-consumer subscriptions and queues for the Promise and iterator APIs.

use rquickjs::Array;
use rquickjs::CatchResultExt;
use rquickjs::Class;
use rquickjs::Ctx;
use rquickjs::Function;
use rquickjs::IntoJs;
use rquickjs::JsLifetime;
use rquickjs::Object;
use rquickjs::Result;
use rquickjs::Value;
use rquickjs::class::Trace;
use rquickjs::function::This;
use std::collections::VecDeque;

#[derive(Clone, Trace, JsLifetime)]
struct Registration<'js> {
  name: Value<'js>,
  listener: Function<'js>,
}

impl<'js> Registration<'js> {
  fn call(self, source: &Object<'js>, method: &str) -> Result<()> {
    let function: Function = source.get(method)?;
    function.call((This(source.clone()), self.name, self.listener))
  }
}

#[derive(Trace, JsLifetime)]
#[rquickjs::class]
pub struct Subscription<'js> {
  // Taking the source closes the group before running any removal hooks.
  source: Option<Object<'js>>,
  registrations: VecDeque<Registration<'js>>,
  buffered: VecDeque<Array<'js>>,
  pending: VecDeque<Object<'js>>,
}

type Group<'js> = Class<'js, Subscription<'js>>;

pub fn subscribe<'js>(
  ctx: Ctx<'js>,
  source: Object<'js>,
) -> Result<Group<'js>> {
  Class::instance(
    ctx,
    Subscription {
      source: Some(source),
      registrations: VecDeque::new(),
      buffered: VecDeque::new(),
      pending: VecDeque::new(),
    },
  )
}

#[rquickjs::methods]
impl<'js> Subscription<'js> {
  #[qjs(get)]
  fn closed(&self) -> bool {
    self.source.is_none()
  }

  fn add(
    This(group): This<Group<'js>>,
    name: Value<'js>,
    listener: Function<'js>,
  ) -> Result<()> {
    let Some(source) = group.try_borrow()?.source.clone() else {
      return Ok(());
    };
    let ctx = group.ctx();
    let is_error = name.strict_eq(&"error".into_js(ctx)?);
    let registration = Registration { name, listener };
    {
      let mut state = group.try_borrow_mut()?;
      // Detach error handlers first: removal hooks may emit new errors.
      if is_error {
        state.registrations.push_front(registration.clone());
      } else {
        state.registrations.push_back(registration.clone());
      }
    }
    // on() may throw after inserting, or a newListener hook may close the
    // group before the listener actually reaches the store.
    let result = registration.clone().call(&source, "on").catch(ctx);
    if group.try_borrow()?.closed() {
      let removal = registration.call(&source, "removeListener").catch(ctx);
      return result.and(removal).map_err(|error| error.throw(ctx));
    }
    if let Err(error) = result {
      let _ = Self::close(This(group.clone())).catch(ctx);
      return Err(error.throw(ctx));
    }
    Ok(())
  }

  fn close(This(group): This<Group<'js>>) -> Result<()> {
    let (source, registrations) = {
      let mut state = group.try_borrow_mut()?;
      let Some(source) = state.source.take() else {
        return Ok(());
      };
      (source, std::mem::take(&mut state.registrations))
    };
    let mut failure = None;
    for registration in registrations {
      if let Err(error) = registration
        .call(&source, "removeListener")
        .catch(group.ctx())
      {
        failure.get_or_insert(error);
      }
    }
    if let Some(error) = failure {
      return Err(error.throw(group.ctx()));
    }
    Ok(())
  }

  // A listener in an older dispatch snapshot may run after close. Otherwise
  // return the oldest reader or the new backlog size in the same call.
  fn receive(&mut self, ctx: Ctx<'js>, args: Array<'js>) -> Result<Value<'js>> {
    if self.closed() {
      return Ok(Value::new_undefined(ctx));
    }
    if let Some(read) = self.pending.pop_front() {
      return read.into_js(&ctx);
    }
    self.buffered.push_back(args);
    self.buffered.len().into_js(&ctx)
  }

  fn shift(&mut self) -> Option<Array<'js>> {
    self.buffered.pop_front()
  }

  #[qjs(get)]
  fn length(&self) -> usize {
    self.buffered.len()
  }

  fn wait(&mut self, read: Object<'js>) {
    self.pending.push_back(read);
  }

  fn reader(&mut self) -> Option<Object<'js>> {
    self.pending.pop_front()
  }
}
