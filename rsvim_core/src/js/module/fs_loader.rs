//! Fs (filesystem) module loader.

use crate::cfg::path_cfg::PATH_CONFIG;
use crate::js::module::ModulePath;
use crate::js::module::ModuleSource;
use crate::prelude::*;
use crate::util::paths;
use oxc_resolver::ResolveOptions as OxcResolveOptions;
use oxc_resolver::Resolver as OxcResolver;
use rquickjs::Ctx;
use rquickjs::Error as JsError;
use rquickjs::Module;
use rquickjs::Result as JsResult;
use rquickjs::loader::ImportAttributes;
use rquickjs::loader::Loader;
use rquickjs::loader::Resolver;
use rquickjs::module::Declared;

/// Checks if path is a JSON file.
fn is_json_import(path: &Path) -> bool {
  path
    .extension()
    .map(|value| value == "json")
    .unwrap_or(false)
}

/// Wraps JSON data into an ES module (using v8's built in objects).
fn wrap_json(source: &str) -> String {
  format!("export default JSON.parse(`{source}`);")
}

/// Loads contents from a file.
fn load_source(path: &Path) -> TheResult<ModuleSource> {
  match std::fs::read_to_string(path) {
    Ok(source) => {
      let source = if is_json_import(path) {
        wrap_json(source.as_str())
      } else {
        source
      };
      Ok(source)
    }
    Err(e) => Err(TheErr::LoadModuleFailed(
      path.to_string_lossy().to_string(),
      e,
    )),
  }
}

/// Loads import as file.
fn load_as_file(path: &Path) -> TheResult<(PathBuf, ModuleSource)> {
  // If path is a file.
  if path.is_file() {
    return match load_source(path) {
      Ok(source) => Ok((path.to_path_buf(), source)),
      Err(e) => Err(e),
    };
  }

  Err(TheErr::ModuleNotFound(path.to_string_lossy().to_string()))
}

fn create_resolve_opts() -> OxcResolveOptions {
  OxcResolveOptions {
    extensions: vec![".js".into()],
    extension_alias: vec![(".js".into(), vec![".js".into()])],
    modules: vec![
      PATH_CONFIG.config_home().to_string_lossy().to_string(),
      PATH_CONFIG
        .config_home()
        .join("node_modules")
        .to_string_lossy()
        .to_string(),
      "node_modules".to_string(),
    ],
    // builtin_modules: false,
    ..OxcResolveOptions::default()
  }
}

/// Resolves module specifiers against the local filesystem.
///
/// It tries to resolve npm packages, thus we can directly use npm registry to
/// maintain plugins. But node/npm have quite a history, it requires quite an
/// effort to be fully compatible with, we only choose to maintain a small
/// subset (at least for now):
///
/// 1. The "common js" standard is not supported.
/// 2. The `cjs` file extension is not supported.
/// 3. The `require` keyword is not supported.
///
/// For more details about node/npm package, please see: <https://nodejs.org/api/packages.html>.
pub struct FsResolver {
  resolver: OxcResolver,
}

impl Default for FsResolver {
  fn default() -> Self {
    Self::new()
  }
}

impl FsResolver {
  pub fn new() -> Self {
    Self {
      resolver: OxcResolver::new(create_resolve_opts()),
    }
  }

  /// Resolve module path by specifier in local filesystem.
  #[cfg(not(test))]
  pub fn resolve(&self, base: &str, specifier: &str) -> TheResult<ModulePath> {
    self.resolve_impl(&self.resolver, base, specifier)
  }

  /// Resolve module path by specifier in local filesystem.
  ///
  /// Unlike the production variant, the resolver is rebuilt on every call:
  /// tests point `$RSVIM_CONFIG` elsewhere from case to case, and a cached
  /// resolver would keep answering against the previous home directory.
  #[cfg(test)]
  pub fn resolve(&self, base: &str, specifier: &str) -> TheResult<ModulePath> {
    let resolver = OxcResolver::new(create_resolve_opts());
    self.resolve_impl(&resolver, base, specifier)
  }

  fn resolve_impl(
    &self,
    resolver: &OxcResolver,
    base: &str,
    specifier: &str,
  ) -> TheResult<ModulePath> {
    let base = Path::new(base).to_path_buf();
    trace!(
      "|FsResolver::resolve| base:{:?}, specifier:{:?}",
      base, specifier
    );

    match resolver.resolve(&base, specifier) {
      Ok(resolution) => Ok(resolution.path().to_string_lossy().to_string()),
      Err(_) => Err(TheErr::ModuleNotFound(specifier.to_string())),
    }
  }
}

// The two traits below are the resolution and loading half of the filesystem
// loader, in rquickjs' vocabulary. QuickJS walks the dependency graph itself and
// calls back through them, so this is where the filesystem loader actually gets
// used from: the engine resolves `import "./x.js"` by asking `FsResolver`,
// then asks `FsLoader` for the source.
//
// Errors are reported as resolving/loading failures rather than thrown
// exceptions, because that is what tells QuickJS' tuple dispatch to try the
// next loader (see `rquickjs::loader`'s impl for tuples). A plain thrown
// exception would end the search instead.

impl Resolver for FsResolver {
  fn resolve<'js>(
    &mut self,
    _ctx: &Ctx<'js>,
    base: &str,
    name: &str,
    _attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<String> {
    // QuickJS hands the resolver the importing module's *file path* (the name
    // it knows the module by), while `oxc_resolver` resolves a specifier
    // against a *directory*. The V8 backend did the same `maybe_parent` hop
    // before resolving; dropping it made every relative import resolve
    // against `<importer>.js/` and fail.
    let base = paths::maybe_parent(base).to_string_lossy().to_string();
    self
      .resolve_impl(&self.resolver, &base, name)
      .map_err(|_| JsError::new_resolving(base, name))
  }
}

/// Loads module sources from the local filesystem.
pub struct FsLoader;

impl Default for FsLoader {
  fn default() -> Self {
    Self
  }
}

impl FsLoader {
  pub fn new() -> Self {
    Self
  }

  /// Load module source by its module path, it can be either a file path, or a directory path.
  pub fn load(&self, specifier: &str) -> TheResult<ModuleSource> {
    // Load source.
    let path = Path::new(specifier);
    let maybe_source = load_as_file(path)?;
    Ok(maybe_source.1)
  }
}

impl Loader for FsLoader {
  fn load<'js>(
    &mut self,
    ctx: &Ctx<'js>,
    name: &str,
    _attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<Module<'js, Declared>> {
    let source = load_as_file(Path::new(name))
      .map_err(|e| JsError::new_loading_message(name, e.to_string()))?;
    Module::declare(ctx.clone(), name.to_string(), source.1)
  }
}
