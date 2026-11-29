//! Module resolution and loading for the QuickJS-ng backend.
//!
//! QuickJS walks the dependency graph itself: `Module::eval` calls back into the
//! loader for every `import` it meets, so the whole `fetch_module_tree` /
//! `ModuleMap` machinery the v8 backend needs has no counterpart here. All this
//! needs to do is hand back source for the modules baked into the binary.

use crate::js::CORE_MODULES;
use rquickjs::Ctx;
use rquickjs::Error;
use rquickjs::Module;
use rquickjs::loader::ImportAttributes;
use rquickjs::loader::Loader;
use rquickjs::loader::Resolver;
use rquickjs::module::Declared;

/// Resolves the built-in `rsvim:*` modules.
///
/// Everything else is passed through untouched so a later resolver in the tuple
/// (a filesystem resolver, the import map) can claim it. Returning an error here
/// would abort the chain instead of letting the next resolver try.
pub struct CoreResolver;

impl Resolver for CoreResolver {
  fn resolve<'js>(
    &mut self,
    _ctx: &Ctx<'js>,
    base: &str,
    name: &str,
    _attributes: Option<ImportAttributes<'js>>,
  ) -> rquickjs::Result<String> {
    if CORE_MODULES.contains_key(name) {
      Ok(name.to_string())
    } else {
      Err(Error::new_resolving(base, name))
    }
  }
}

/// Loads the built-in `rsvim:*` modules from the copy compiled into the binary.
pub struct CoreLoader;

impl Loader for CoreLoader {
  fn load<'js>(
    &mut self,
    ctx: &Ctx<'js>,
    name: &str,
    _attributes: Option<ImportAttributes<'js>>,
  ) -> rquickjs::Result<Module<'js, Declared>> {
    let source = CORE_MODULES
      .get(name)
      .ok_or_else(|| Error::new_loading(name))?;
    Module::declare(ctx.clone(), name, source.as_bytes())
  }
}
