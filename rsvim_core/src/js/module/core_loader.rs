//! Resolution and loading of the built-in `rsvim:*` modules.
//!
//! The editor APIs live on the `Rsvim` global object (see
//! [`install_rsvim_global`](crate::js::binding::install_rsvim_global)). Each
//! `rsvim:<name>` module only re-exports `Rsvim.<name>` as its default export,
//! so `import buf from "rsvim:buf"` and `Rsvim.buf` are the same object.

use rquickjs::Ctx;
use rquickjs::Error as JsError;
use rquickjs::Module;
use rquickjs::Result as JsResult;
use rquickjs::loader::ImportAttributes;
use rquickjs::loader::Loader;
use rquickjs::loader::Resolver;
use rquickjs::module::Declared;

/// Names of the built-in modules, each is imported as `rsvim:<name>`.
pub const CORE_MODULES: [&str; 6] =
  ["buf", "cmd", "fs", "opt", "process", "syn"];

/// Returns the API name of a built-in module specifier, e.g. `buf` for
/// `rsvim:buf`.
fn core_module_name(specifier: &str) -> Option<&str> {
  specifier
    .strip_prefix("rsvim:")
    .filter(|name| CORE_MODULES.contains(name))
}

/// Resolves the built-in `rsvim:*` modules.
///
/// Everything else is rejected with a resolving error, which makes the tuple
/// impl fall through to the next resolver. Any other error would abort the
/// chain instead.
pub struct CoreResolver;

impl Resolver for CoreResolver {
  fn resolve<'js>(
    &mut self,
    _ctx: &Ctx<'js>,
    base: &str,
    name: &str,
    attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<String> {
    if core_module_name(name).is_none() {
      return Err(JsError::new_resolving(base, name));
    }
    // A built-in module is a JavaScript module, like Node.js it must have no
    // `type` import attribute.
    let actual = match attributes {
      Some(attributes) => attributes.get_type()?,
      None => None,
    };
    if let Some(t) = actual {
      return Err(JsError::new_resolving_message(
        base,
        name,
        format!(
          r#"a JavaScript module does not support the import attribute `type: "{t}"`"#
        ),
      ));
    }
    Ok(name.to_string())
  }
}

/// Loads the built-in `rsvim:*` modules.
///
/// Everything else is rejected with a loading error, which makes the tuple
/// impl fall through to the next loader.
pub struct CoreLoader;

impl Loader for CoreLoader {
  fn load<'js>(
    &mut self,
    ctx: &Ctx<'js>,
    name: &str,
    _attributes: Option<ImportAttributes<'js>>,
  ) -> JsResult<Module<'js, Declared>> {
    let api =
      core_module_name(name).ok_or_else(|| JsError::new_loading(name))?;
    Module::declare(ctx.clone(), name, format!("export default Rsvim.{api};"))
  }
}
