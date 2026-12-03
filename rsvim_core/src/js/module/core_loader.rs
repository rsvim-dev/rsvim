//! Resolution and loading of the built-in `rsvim:*` modules.
//!
//! QuickJS walks the dependency graph itself and calls back into the
//! registered resolver and loader for every `import` it meets. All this needs
//! to do is hand back source for the modules baked into the binary; files on
//! disk are left to [`fs_loader`](crate::js::module::fs_loader).
//!
//! That source is [`CORE_MODULES`] below: the javascript modules are compiled
//! by `tsc`, bundled by `rollup` (see `rollup.config.js`), minified by `terser`
//! into `./js/*.min.js` (see the `bundle` recipe in `justfile`), and embedded
//! into the binary at compile time, so no file is needed at runtime.

use crate::prelude::*;
use rquickjs::Ctx;
use rquickjs::Error;
use rquickjs::Module;
use rquickjs::loader::ImportAttributes;
use rquickjs::loader::Loader;
use rquickjs::loader::Resolver;
use rquickjs::module::Declared;
use std::sync::LazyLock;

/// Builtin modules, maps from the module specifier to its source code.
///
/// The `rsvim:` prefix indicates a core module, see [`CoreLoader`].
pub static CORE_MODULES: LazyLock<FoldMap<&'static str, &'static str>> =
  LazyLock::new(|| {
    let modules = vec![
      (
        "rsvim:buf",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/js/buf.min.js")),
      ),
      (
        "rsvim:cmd",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/js/cmd.min.js")),
      ),
      (
        "rsvim:fs",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/js/fs.min.js")),
      ),
      (
        "rsvim:opt",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/js/opt.min.js")),
      ),
      (
        "rsvim:process",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/js/process.min.js")),
      ),
      (
        "rsvim:syn",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/js/syn.min.js")),
      ),
    ];
    FoldMap::from_iter(modules)
  });

/// Resolves the built-in `rsvim:*` modules.
///
/// Everything else is rejected with a resolving error, which makes the tuple
/// impl fall through to the next resolver
/// ([`FsResolver`](crate::js::module::FsResolver)). Any other error would abort
/// the chain instead.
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
