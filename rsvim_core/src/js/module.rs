//! Module loading and host-provided metadata.
//!
//! The loaders live in the submodules: [`core_loader`] hands the built-in
//! `rsvim:*` modules to the engine, [`fs_loader`] does the same for files on
//! disk. The editor APIs are installed on the `Rsvim` global object, see
//! [`install_rsvim_global`](crate::js::binding::install_rsvim_global), and the
//! `rsvim:*` modules re-export them.

pub mod core_loader;
pub mod fs_loader;
use crate::evloop::path_cfg::PathConfig;
use crate::js::binding::set_function_to;
use crate::prelude::*;
use crate::util::paths;
pub use core_loader::CoreLoader;
pub use core_loader::CoreResolver;
pub use fs_loader::FsLoader;
pub use fs_loader::FsResolver;
use rquickjs::Coerced;
use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::Module;
use rquickjs::Result as JsResult;
use rquickjs::function::Opt;
use rquickjs::loader::ImportAttributes;
use rquickjs::loader::Loader;
use rquickjs::loader::Resolver;
use rquickjs::module::Declared;
use url::Url;

#[cfg(test)]
mod core_loader_tests;
#[cfg(test)]
mod fs_loader_tests;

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
    let is_main = self.config_entry.as_deref() == Some(Path::new(name));
    let url = if name.starts_with('<') && name.ends_with('>') {
      None
    } else {
      // Inline source may have a filename but no file on disk, so fall back to
      // a lexical absolute path. It must also drop `.` and `..`, which
      // `std::path::absolute` keeps on Unix: `Url::from_file_path` copies
      // `/a/../b.js` into `file:///a/../b.js` as is, while parsing that URL
      // normalizes it to `file:///b.js`. The module name would then differ
      // from the URL that a relative import of the same file resolves to.
      let path = std::fs::canonicalize(name).or_else(|_| {
        Path::new(name).absolutize().map(|path| path.into_owned())
      })?;
      Some(Url::from_file_path(path).map_err(|_| {
        rquickjs::Error::new_loading_message(name, "invalid module path")
      })?)
    };
    let name = url.as_ref().map_or(name, Url::as_str);
    let module = Module::declare(ctx.clone(), name, source)?;
    self.set_import_meta(&module, name, url.as_ref(), is_main)?;
    Ok(module)
  }

  fn set_import_meta<'js>(
    &self,
    module: &Module<'js, Declared>,
    name: &str,
    url: Option<&Url>,
    is_main: bool,
  ) -> JsResult<()> {
    let meta = module.meta()?;
    meta.set("url", name)?;
    meta.set("main", is_main)?;
    if let Some(url) = url {
      let path = url.to_file_path().map_err(|_| {
        rquickjs::Error::new_loading_message(name, "invalid module URL")
      })?;
      meta.set("filename", path.to_string_lossy().as_ref())?;
      meta.set(
        "dirname",
        paths::maybe_parent(&path).to_string_lossy().as_ref(),
      )?;
    }

    let importer = name.to_owned();
    let resolver = self.fs_resolver.clone();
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
        resolver.resolve_meta(&importer, &specifier).map_err(|_| {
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
  /// Resolves module identities for the engine.
  fn resolve<'js>(
    &mut self,
    ctx: &Ctx<'js>,
    base: &str,
    name: &str,
    attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<String> {
    Resolver::resolve(&mut self.fs_resolver, ctx, base, name, attributes)
  }
}

impl Loader for ModuleLoader {
  fn load<'js>(
    &mut self,
    ctx: &Ctx<'js>,
    name: &str,
    _attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<Module<'js, Declared>> {
    let url = Url::parse(name)
      .map_err(|e| rquickjs::Error::new_loading_message(name, e.to_string()))?;
    let module = FsLoader.load_url(ctx, &url)?;
    self.set_import_meta(&module, name, Some(&url), false)?;
    Ok(module)
  }
}
