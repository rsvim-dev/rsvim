//! Native listener storage, synchronous dispatch and async event queues.

mod subscription;
use crate::js::binding::set_function_to;
use rquickjs::Array;
use rquickjs::Atom;
use rquickjs::Class;
use rquickjs::Ctx;
use rquickjs::Function;
use rquickjs::JsLifetime;
use rquickjs::Object;
use rquickjs::Result;
use rquickjs::Value;
use rquickjs::class::Trace;
use rquickjs::function::Args;
use rquickjs::function::Opt;
use rquickjs::function::This;
use rquickjs::object::Filter;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::rc::Rc;

// A dispatch holds one function or shares the list with the store. Only a
// write during dispatch needs a separate copy of the active list.
#[derive(Clone, Trace, JsLifetime)]
enum Listeners<'js> {
  One(Function<'js>),
  Many(Rc<Vec<Function<'js>>>),
}

impl<'js> Listeners<'js> {
  fn as_slice(&self) -> &[Function<'js>] {
    match self {
      Self::One(f) => std::slice::from_ref(f),
      Self::Many(list) => list,
    }
  }

  fn add(&mut self, listener: Function<'js>, prepend: bool) {
    match self {
      Self::One(first) => {
        let pair = if prepend {
          vec![listener, first.clone()]
        } else {
          vec![first.clone(), listener]
        };
        *self = Self::Many(Rc::new(pair));
      }
      Self::Many(list) => {
        let list = Rc::make_mut(list);
        if prepend {
          list.insert(0, listener);
        } else {
          list.push(listener);
        }
      }
    }
  }
}

#[derive(Trace, JsLifetime)]
struct Slot<'js> {
  order: u64,
  listeners: Listeners<'js>,
}

#[derive(Trace, JsLifetime)]
#[rquickjs::class]
struct Store<'js> {
  owner: Object<'js>,
  slots: HashMap<Atom<'js>, Slot<'js>>,
  next_order: u64,
}

type Handle<'js> = Class<'js, Store<'js>>;

fn create<'js>(ctx: Ctx<'js>, owner: Object<'js>) -> Result<Handle<'js>> {
  Class::instance(
    ctx,
    Store {
      owner,
      slots: HashMap::new(),
      next_order: 0,
    },
  )
}

fn notify<'js>(
  handle: &Handle<'js>,
  hook: &str,
  name: Value<'js>,
  listener: &Function<'js>,
) -> Result<()> {
  let key = Atom::from_str(handle.ctx().clone(), hook)?;
  if handle.try_borrow()?.slots.contains_key(&key) {
    let owner = handle.try_borrow()?.owner.clone();
    let emit: Function = owner.get("emit")?;
    let original: Option<Value> = listener.get("listener")?;
    let callback = original.unwrap_or_else(|| listener.clone().into_value());
    emit.call::<_, ()>((This(owner), hook, name, callback))?;
  }
  Ok(())
}

fn add<'js>(
  handle: Handle<'js>,
  name: Value<'js>,
  listener: Function<'js>,
  prepend: bool,
) -> Result<()> {
  // The hook can replace the entire store or add to the same event.
  notify(&handle, "newListener", name.clone(), &listener)?;
  let key = Atom::from_value(handle.ctx().clone(), &name)?;
  let mut store = handle.try_borrow_mut()?;
  let order = store.next_order;
  match store.slots.entry(key) {
    Entry::Occupied(mut slot) => {
      slot.get_mut().listeners.add(listener, prepend)
    }
    Entry::Vacant(slot) => {
      slot.insert(Slot {
        order,
        listeners: Listeners::One(listener),
      });
      store.next_order += 1;
    }
  }
  Ok(())
}

fn emit<'js>(
  handle: Handle<'js>,
  name: Value<'js>,
  values: Array<'js>,
) -> Result<bool> {
  let ctx = handle.ctx();
  let key = Atom::from_value(ctx.clone(), &name)?;
  let (owner, listeners) = {
    let store = handle.try_borrow()?;
    let Some(slot) = store.slots.get(&key) else {
      return Ok(false);
    };
    (store.owner.clone(), slot.listeners.clone())
  };
  let len = values.len();
  for listener in listeners.as_slice() {
    let mut args = Args::new(ctx.clone(), len);
    args.this(owner.clone())?;
    for i in 0..len {
      args.push_arg(values.get::<Value>(i)?)?;
    }
    listener.call_arg::<()>(args)?;
  }
  Ok(true)
}

fn remove<'js>(
  handle: Handle<'js>,
  name: Value<'js>,
  target: Function<'js>,
) -> Result<()> {
  let key = Atom::from_value(handle.ctx().clone(), &name)?;
  // Reading .listener can invoke a JS getter. Search a snapshot, then drop
  // it before mutating so ordinary removals can reuse the allocation.
  let Some(listeners) = handle
    .try_borrow()?
    .slots
    .get(&key)
    .map(|s| s.listeners.clone())
  else {
    return Ok(());
  };
  let mut matched = None;
  for listener in listeners.as_slice().iter().rev() {
    if listener == &target
      || listener.get::<_, Value>("listener")? == *target.as_value()
    {
      matched = Some(listener.clone());
      break;
    }
  }
  drop(listeners);
  let Some(removed) = matched else {
    return Ok(());
  };
  {
    let mut store = handle.try_borrow_mut()?;
    let Some(slot) = store.slots.get_mut(&key) else {
      return Ok(());
    };
    match &mut slot.listeners {
      Listeners::One(f) if f == &removed => {
        store.slots.remove(&key);
      }
      Listeners::One(_) => return Ok(()),
      Listeners::Many(list) => {
        let Some(index) = list.iter().rposition(|f| f == &removed) else {
          return Ok(());
        };
        let list = Rc::make_mut(list);
        list.remove(index);
        if list.len() == 1 {
          slot.listeners = Listeners::One(list.remove(0));
        }
      }
    }
  }
  notify(&handle, "removeListener", name, &removed)
}

fn list<'js>(
  handle: Handle<'js>,
  name: Value<'js>,
) -> Result<Vec<Function<'js>>> {
  let key = Atom::from_value(handle.ctx().clone(), &name)?;
  let store = handle.try_borrow()?;
  Ok(
    store
      .slots
      .get(&key)
      .map(|slot| slot.listeners.as_slice().to_vec())
      .unwrap_or_default(),
  )
}

fn names<'js>(handle: Handle<'js>) -> Result<Vec<Value<'js>>> {
  // Let QuickJS order integer indices, strings and symbols as own keys.
  let keys = Object::new_proto(handle.ctx().clone(), None)?;
  let store = handle.try_borrow()?;
  let mut slots: Vec<_> = store.slots.iter().collect();
  slots.sort_unstable_by_key(|(_, slot)| slot.order);
  for (key, _) in slots {
    keys.set(key.clone(), true)?;
  }
  keys.own_keys(Filter::new().string().symbol()).collect()
}

fn has_removal_hook(handle: Handle<'_>) -> Result<bool> {
  let hook = Atom::from_str(handle.ctx().clone(), "removeListener")?;
  Ok(handle.try_borrow()?.slots.contains_key(&hook))
}

fn clear<'js>(handle: Handle<'js>, name: Opt<Value<'js>>) -> Result<()> {
  if let Some(name) = name.0 {
    let key = Atom::from_value(handle.ctx().clone(), &name)?;
    handle.try_borrow_mut()?.slots.remove(&key);
  } else {
    let mut store = handle.try_borrow_mut()?;
    store.slots = HashMap::new();
    store.next_order = 0;
  }
  Ok(())
}

/// Installs the native operations used by the TypeScript EventEmitter.
pub fn install<'js>(ctx: &Ctx<'js>, internal: &Object<'js>) -> Result<()> {
  set_function_to(ctx, internal, "events_create", create)?;
  set_function_to(ctx, internal, "events_add", add)?;
  set_function_to(ctx, internal, "events_emit", emit)?;
  set_function_to(ctx, internal, "events_remove", remove)?;
  set_function_to(ctx, internal, "events_has_removal_hook", has_removal_hook)?;
  set_function_to(ctx, internal, "events_clear", clear)?;
  set_function_to(ctx, internal, "events_list", list)?;
  set_function_to(ctx, internal, "events_names", names)?;
  set_function_to(ctx, internal, "events_subscribe", subscription::subscribe)?;
  Ok(())
}
