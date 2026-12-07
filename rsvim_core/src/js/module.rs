//! Module loading and host-provided metadata.
//!
//! The loaders live in the submodules: [`core_loader`] holds the sources baked
//! into the binary and hands them to the engine, [`fs_loader`] does the same for
//! files on disk.

pub mod core_loader;
pub mod fs_loader;
use crate::evloop::path_cfg::PathConfig;
use crate::js::binding::set_function_to;
use crate::prelude::*;
use crate::util::paths;
pub use core_loader::CORE_MODULES;
pub use core_loader::CoreLoader;
pub use core_loader::CoreResolver;
pub use fs_loader::FsLoader;
pub use fs_loader::FsResolver;
use rquickjs::Coerced;
use rquickjs::Ctx;
use rquickjs::Error as JsError;
use rquickjs::Exception;
use rquickjs::Module;
use rquickjs::Result as JsResult;
use rquickjs::function::Opt;
use rquickjs::loader::ImportAttributes;
use rquickjs::loader::Loader;
use rquickjs::loader::Resolver;
use rquickjs::module::Declared;

#[cfg(test)]
mod core_loader_tests;
#[cfg(test)]
mod fs_loader_tests;

/// The identity of a loaded module.
pub type ModulePath = String;

/// The source text of a loaded module.
pub type ModuleSource = String;

/// Initializes the same metadata for entry modules and imported dependencies.
#[derive(Clone)]
pub struct ModuleLoader {
  fs_resolver: FsResolver,
  config_entry: Option<PathBuf>,
}

impl ModuleLoader {
  /// Creates a module loader for the editor's configuration paths.
  pub fn new(path_config: &PathConfig) -> Self {
    Self {
      fs_resolver: FsResolver::new(path_config),
      config_entry: path_config.config_entry().clone(),
    }
  }

  /// Declares an ES module and initializes its `import.meta`.
  pub fn declare<'js>(
    &self,
    ctx: &Ctx<'js>,
    name: &str,
    source: String,
  ) -> JsResult<Module<'js, Declared>> {
    let module = Module::declare(ctx.clone(), name, source)?;
    self.set_import_meta(&module, name)?;
    Ok(module)
  }

  fn set_import_meta<'js>(
    &self,
    module: &Module<'js, Declared>,
    name: &str,
  ) -> JsResult<()> {
    let meta = module.meta()?;
    let path = Path::new(name);
    if CORE_MODULES.contains_key(name)
      || (name.starts_with('<') && name.ends_with('>'))
    {
      meta.set("url", name)?;
    } else {
      // Inline source and files removed after loading may lack a real path.
      let filepath = path
        .normalize()
        .or_else(|_| path.absolutize().map(|path| path.into_owned()))
        .unwrap_or_else(|_| path.to_path_buf());
      let dirname = paths::maybe_parent(&filepath).to_string_lossy();
      meta.set("filename", name)?;
      meta.set("dirname", dirname.as_ref())?;
      meta.set("url", format!("file://{}", filepath.to_string_lossy()))?;
    }
    meta.set("main", self.config_entry.as_deref() == Some(path))?;

    let importer = name.to_owned();
    let resolver = self.clone();
    set_function_to(
      module.ctx(),
      &meta,
      "resolve",
      move |ctx: Ctx<'js>, specifier: Opt<Coerced<String>>| {
        let Some(Coerced(specifier)) = specifier.0 else {
          return Err(Exception::throw_type(
            &ctx,
            &TheErr::ArgumentsNotEnough.to_string(),
          ));
        };
        resolver
          .clone()
          .resolve(&ctx, &importer, &specifier, None)
          .map_err(|_| {
            Exception::throw_type(
              &ctx,
              &TheErr::ModuleNotFound(specifier).to_string(),
            )
          })
      },
    )
  }
}

impl Resolver for ModuleLoader {
  /// Resolves built-in `rsvim:*` modules first, then falls back to the
  /// filesystem. Shared by the engine and `import.meta.resolve`.
  fn resolve<'js>(
    &mut self,
    ctx: &Ctx<'js>,
    base: &str,
    name: &str,
    attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<String> {
    match CoreResolver.resolve(ctx, base, name, attributes.clone()) {
      Err(JsError::Resolving { .. }) => {
        Resolver::resolve(&mut self.fs_resolver, ctx, base, name, attributes)
      }
      result => result,
    }
  }
}

impl Loader for ModuleLoader {
  fn load<'js>(
    &mut self,
    ctx: &Ctx<'js>,
    name: &str,
    attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<Module<'js, Declared>> {
    let module = (CoreLoader, FsLoader).load(ctx, name, attributes)?;
    self.set_import_meta(&module, name)?;
    Ok(module)
  }
}
