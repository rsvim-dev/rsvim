//! Fs (filesystem) module loader.

use crate::evloop::path_cfg::PathConfig;
use crate::prelude::*;
use oxc_resolver::Resolution;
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
use std::path::Component;
use std::sync::Arc;
use url::Url;

/// The name rquickjs gives a script evaluated without a filename (see
/// `Ctx::eval_with_options`), e.g. the `:js` command. It is also the `base` of
/// the `import()` calls in that script.
pub const EVAL_SCRIPT_NAME: &str = "eval_script";

/// The name QuickJS gives code compiled by `eval`, `new Function` and the other
/// function constructors (see `JS_EvalObject` in `quickjs.c`). It is also the
/// `base` of the `import()` calls in that code, instead of the importer's URL.
pub const EVAL_INPUT_NAME: &str = "<input>";

/// Checks if path is a JSON file.
fn is_json_import(path: &Path) -> bool {
  path
    .extension()
    .map(|value| value == "json")
    .unwrap_or(false)
}

/// Validates and wraps JSON data into an ES module (using the built-in
/// `JSON.parse`).
fn wrap_json(path: &Path, source: &str) -> TheResult<String> {
  // Validate first, so invalid JSON fails at load time with a clear
  // message, instead of a `SyntaxError` thrown by `JSON.parse`.
  if let Err(e) = serde_json::from_str::<serde::de::IgnoredAny>(source) {
    return Err(TheErr::LoadModuleFailed(
      path.to_string_lossy().to_string(),
      e.into(),
    ));
  }
  // The source is embedded as a JS string literal (escaped by `serde_json`),
  // so its content is never interpreted as code.
  let literal = serde_json::to_string(source).unwrap();
  Ok(format!("export default JSON.parse({literal});"))
}

/// Loads contents from a file.
fn load_source(path: &Path) -> TheResult<String> {
  match std::fs::read_to_string(path) {
    Ok(source) => {
      let source = if is_json_import(path) {
        wrap_json(path, source.as_str())?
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

fn create_resolve_opts(path_config: &PathConfig) -> OxcResolveOptions {
  OxcResolveOptions {
    extensions: vec![".js".into()],
    extension_alias: vec![(".js".into(), vec![".js".into()])],
    // Match the `import` condition (ESM semantics) so that `exports` and
    // `imports` maps select the ES module entry, not the `require`/`default`
    // (usually CommonJS) one. We deliberately don't match `node`, because
    // Rsvim is not Node.js and such entries may depend on `node:*` builtins.
    condition_names: vec!["import".into(), "module-sync".into()],
    // The relative "node_modules" must come first, so a package always finds
    // its own nested dependencies before the ones installed in config home.
    modules: vec![
      "node_modules".to_string(),
      path_config
        .config_home()
        .join("node_modules")
        .to_string_lossy()
        .to_string(),
      path_config.config_home().to_string_lossy().to_string(),
    ],
    // Same as node, don't append extensions or resolve a directory's
    // `index.js` for a specifier, e.g. `pkg/lib/sub` or an absolute path. A
    // bare package name (`pkg`) still resolves its `main` or `index.js`.
    fully_specified: true,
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
#[derive(Clone)]
pub struct FsResolver {
  resolver: Arc<OxcResolver>,
}

impl FsResolver {
  pub fn new(path_config: &PathConfig) -> Self {
    Self {
      resolver: Arc::new(OxcResolver::new(create_resolve_opts(path_config))),
    }
  }

  fn lookup(&self, directory: &Path, name: &str) -> TheResult<Resolution> {
    self
      .resolver
      .resolve(directory, name)
      .map_err(|_| TheErr::ModuleNotFound(name.into()))
  }

  /// Resolve a module identity without requiring a URL-relative file to exist.
  pub fn resolve_meta(&self, base: &str, name: &str) -> TheResult<String> {
    self
      .resolve_url(base, name, ResolveFor::Metadata)
      .map(Into::into)
  }

  fn resolve_url(
    &self,
    base: &str,
    name: &str,
    purpose: ResolveFor,
  ) -> TheResult<Url> {
    let missing = || TheErr::ModuleNotFound(name.into());
    // A `base` that is not a module URL comes from code that is not a file:
    // - `EVAL_SCRIPT_NAME`: a script evaluated without a filename, e.g. the
    //   `:js` command, see `JsRuntime::execute_script`.
    // - `EVAL_INPUT_NAME`: code compiled by `eval` or `new Function`.
    let base = if base == EVAL_SCRIPT_NAME || base == EVAL_INPUT_NAME {
      // Synthetic scripts have no importer on disk; resolve from cwd.
      Url::from_directory_path(std::env::current_dir().map_err(|_| missing())?)
        .map_err(|_| missing())?
    } else {
      Url::parse(base).map_err(|_| missing())?
    };
    let directory = file_path(&base.join(".").map_err(|_| missing())?)?;
    // `components()` treats `.\` and `..\` as relative on Windows only.
    let is_relative = name.starts_with(['/', '?'])
      || matches!(
        Path::new(name).components().next(),
        Some(Component::CurDir | Component::ParentDir)
      );
    let url = if is_relative {
      base.join(name).map_err(|_| missing())?
    } else {
      // A native absolute Windows path can look like a URL with a one-letter scheme.
      if cfg!(windows) && Path::new(name).is_absolute() {
        return self.resolve_package_or_path(&directory, name);
      }
      match Url::parse(name) {
        Ok(url) => url,
        Err(url::ParseError::RelativeUrlWithoutBase) => {
          // Bare package names and #imports are package requests, not URL references.
          return self.resolve_package_or_path(&directory, name);
        }
        Err(_) => return Err(missing()),
      }
    };
    let path = file_path(&url)?;
    // Same as node, a URL specifier must point to the file itself: no
    // extension is appended, and a directory is not resolved to its
    // `index.js` or `package.json` entry.
    let path = if path.is_file() {
      path.canonicalize().map_err(|_| missing())?
    } else if matches!(purpose, ResolveFor::Metadata) && !path.exists() {
      return Ok(url);
    } else {
      return Err(missing());
    };
    let mut result = Url::from_file_path(path).map_err(|_| missing())?;
    result.set_query(url.query());
    result.set_fragment(url.fragment());
    Ok(result)
  }

  fn resolve_package_or_path(
    &self,
    directory: &Path,
    name: &str,
  ) -> TheResult<Url> {
    let resolution = self.lookup(directory, name)?;
    let mut url = Url::from_file_path(resolution.path())
      .map_err(|_| TheErr::ModuleNotFound(name.into()))?;
    url.set_query(resolution.query().and_then(|q| q.strip_prefix('?')));
    url.set_fragment(resolution.fragment().and_then(|f| f.strip_prefix('#')));
    Ok(url)
  }
}

#[derive(Clone, Copy)]
enum ResolveFor {
  Import,
  Metadata,
}

fn file_path(url: &Url) -> TheResult<PathBuf> {
  let invalid = || TheErr::ModuleNotFound(url.as_str().into());
  // Reject:
  // - A non-`file:///` URL, which has no path on disk.
  // - An encoded separator in the path, `%2F`, plus `%5C` on Windows (any
  //   case). Decoded, it splits one URL segment into several, e.g. `..%2Fx.js`
  //   survives URL `..` normalization and then reads `../x.js`.
  // - An encoded NUL, `%00`, which no filesystem path can contain.
  if url.scheme() != "file"
    || url.path().as_bytes().windows(3).any(|s| {
      s.eq_ignore_ascii_case(b"%2f")
        || (cfg!(windows) && s.eq_ignore_ascii_case(b"%5c"))
        || s == b"%00"
    })
  {
    return Err(invalid());
  }
  url.to_file_path().map_err(|()| invalid())
}

// The two traits below are the resolution and loading half of the filesystem
// loader, in rquickjs' vocabulary. QuickJS walks the dependency graph itself and
// calls back through them, so this is where the filesystem loader actually gets
// used from: the engine resolves `import "./x.js"` by asking `FsResolver`,
// then asks `FsLoader` for the source.
//
// Errors are reported as resolving/loading failures rather than thrown
// exceptions, because that is what tells rquickjs' tuple dispatch to try the
// next loader (see `rquickjs::loader`'s impl for tuples). A plain thrown
// exception would end the search instead.

impl Resolver for FsResolver {
  fn resolve<'js>(
    &mut self,
    _ctx: &Ctx<'js>,
    base: &str,
    name: &str,
    attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<String> {
    let url = self
      .resolve_url(base, name, ResolveFor::Import)
      .map_err(|_| JsError::new_resolving(base, name))?;
    // Check here instead of in the loader: QuickJS calls the resolver on every
    // import, but calls the loader only once per module.
    check_import_type(&url, attributes)
      .map_err(|msg| JsError::new_resolving_message(base, name, msg))?;
    Ok(url.into())
  }
}

/// Checks the `type` import attribute against the module format, like Node.js:
/// a JSON module needs `type: "json"`, a JavaScript module must have no type.
fn check_import_type(
  url: &Url,
  attributes: Option<ImportAttributes<'_>>,
) -> Result<(), String> {
  let actual = match attributes {
    Some(attributes) => attributes.get_type().map_err(|e| e.to_string())?,
    None => None,
  };
  let is_json = is_json_import(Path::new(url.path()));
  match (is_json, actual.as_deref()) {
    (true, Some("json")) | (false, None) => Ok(()),
    (true, _) => {
      Err(r#"a JSON module needs the import attribute `type: "json"`"#.into())
    }
    (false, Some(t)) => Err(format!(
      r#"a JavaScript module does not support the import attribute `type: "{t}"`"#
    )),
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

  pub fn load_url<'js>(
    &self,
    ctx: &Ctx<'js>,
    url: &Url,
  ) -> JsResult<Module<'js, Declared>> {
    let source = file_path(url)
      .and_then(|p| load_source(&p))
      .map_err(|e| JsError::new_loading_message(url.as_str(), e.to_string()))?;
    Module::declare(ctx.clone(), url.as_str(), source)
  }
}

impl Loader for FsLoader {
  fn load<'js>(
    &mut self,
    ctx: &Ctx<'js>,
    name: &str,
    _attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<Module<'js, Declared>> {
    let url = Url::parse(name)
      .map_err(|e| JsError::new_loading_message(name, e.to_string()))?;
    self.load_url(ctx, &url)
  }
}
