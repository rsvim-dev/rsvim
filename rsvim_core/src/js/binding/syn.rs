//! Syntax APIs.
//!
//! `syn.listParsers`, `syn.getParserMetadata`, `syn.loadParserSync` and
//! `syn.loadParser`.

use crate::js::binding::set_function_to;
use crate::js::ops::OpKind;
use crate::js::ops::spawn_simple_op;
use crate::js::state;
use crate::prelude::*;
use crate::syntax;
use crate::syntax::SyntaxLoadGrammarRequest;
use crate::syntax::SyntaxTreeSitterGrammarRepository;
use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::Object;
use rquickjs::Promise;
use rquickjs::Result as JsResult;
use rquickjs::Value;
use rquickjs::function::Opt;

/// Builds the javascript object `getParserMetadata` hands back.
///
/// Every field becomes a lowerCamelCase property (`fileTypes`, ...), the shape
/// `syn.ParserMetadata` in `types/syn.d.ts` declares. The field set is small
/// enough that spelling it out is cheaper than a macro.
fn metadata_to_object<'js>(
  ctx: &Ctx<'js>,
  metadata: &crate::syntax::SyntaxTreeSitterGrammarMetadata,
) -> JsResult<Object<'js>> {
  let object = Object::new(ctx.clone())?;
  object.set("name", metadata.name.to_string())?;
  object.set("camelcase", metadata.camelcase.to_string())?;
  object.set("scope", metadata.scope.to_string())?;
  object.set("path", metadata.path.to_string_lossy().to_string())?;
  let file_types = metadata
    .file_types
    .iter()
    .map(|t| t.to_string())
    .collect::<Vec<String>>();
  object.set("fileTypes", file_types)?;
  object.set(
    "highlightsPath",
    metadata
      .highlights_path
      .as_ref()
      .map(|p| p.to_string_lossy().to_string()),
  )?;
  object.set("highlightsQuery", metadata.highlights_query.as_deref())?;
  object.set(
    "tagsPath",
    metadata
      .tags_path
      .as_ref()
      .map(|p| p.to_string_lossy().to_string()),
  )?;
  object.set("tagsQuery", metadata.tags_query.as_deref())?;
  object.set(
    "injectionsPath",
    metadata
      .injections_path
      .as_ref()
      .map(|p| p.to_string_lossy().to_string()),
  )?;
  object.set("injectionsQuery", metadata.injections_query.as_deref())?;
  object.set("injectionRegex", metadata.injection_regex.clone())?;
  Ok(object)
}

/// `syn.listParsers()`.
pub fn list_parsers<'js>(ctx: Ctx<'js>) -> JsResult<Vec<String>> {
  trace!("syn.listParsers");
  let state = state(&ctx)?;
  let syntax_manager = state.borrow().editor.syntax_manager.clone();
  let parser_names = lock!(syntax_manager).list_grammar_names();
  trace!("syn.listParsers result:{:?}", parser_names);
  Ok(parser_names.into_iter().map(|n| n.to_string()).collect())
}

/// `syn.getParserMetadata(parserName)`.
///
/// Returns `undefined` when the parser is unknown, as `types/syn.d.ts`
/// declares (`syn.ParserMetadata | undefined`).
pub fn get_parser_metadata<'js>(
  ctx: Ctx<'js>,
  parser_name: String,
) -> JsResult<Option<Object<'js>>> {
  trace!("syn.getParserMetadata:{:?}", parser_name);
  let state = state(&ctx)?;
  let syntax_manager = state.borrow().editor.syntax_manager.clone();
  let syntax_manager = lock!(syntax_manager);
  let metadata = syntax_manager.get_metadata(&parser_name);
  trace!("syn.getParserMetadata result:{:?}", metadata);
  metadata.map(|m| metadata_to_object(&ctx, m)).transpose()
}

/// Reads `{grammarPath}` and absolutizes it.
///
/// `syn.min.js` asserts the object and its `grammarPath` string, so a missing
/// argument only happens for a caller that skips the wrapper. The empty path
/// then absolutizes to the current directory, where loading normally fails
/// with `TreeSitterParserNotFound` (no `tree-sitter.json`).
fn grammar_request<'js>(
  ctx: &Ctx<'js>,
  options: Option<Value<'js>>,
) -> JsResult<SyntaxLoadGrammarRequest> {
  let grammar_path: String = options
    .and_then(|v| v.as_object().cloned())
    .and_then(|object| object.get("grammarPath").ok())
    .unwrap_or_default();
  trace!("syn.loadParser:{:?}", grammar_path);

  match Path::new(&grammar_path).absolutize() {
    Ok(path) => Ok(SyntaxLoadGrammarRequest {
      grammar_path: path.to_path_buf(),
    }),
    Err(_) => Err(Exception::throw_message(
      ctx,
      &TheErr::TreeSitterParserNotFound(grammar_path.into()).to_string(),
    )),
  }
}

/// The names of the parsers a grammar provides.
fn grammar_names(metainfo: &SyntaxTreeSitterGrammarRepository) -> Vec<String> {
  metainfo
    .grammars
    .iter()
    .map(|g| g.name.to_string())
    .collect()
}

/// `syn.loadParserSync(options)`.
///
/// Loads a tree-sitter grammar and returns the parser names it provides.
pub fn load_parser_sync<'js>(
  ctx: Ctx<'js>,
  options: Opt<Value<'js>>,
) -> JsResult<Vec<String>> {
  let req = grammar_request(&ctx, options.0)?;
  let syntax_manager = state(&ctx)?.borrow().editor.syntax_manager.clone();
  syntax::load_syntax_grammar(syntax_manager, &req)
    .map(|metainfo| grammar_names(&metainfo))
    .map_err(|e| Exception::throw_message(&ctx, &e.to_string()))
}

/// `syn.loadParser(options)` -> `Promise<string[]>`.
///
/// The grammar load is a coroutine (`syntax::async_load_syntax_grammar`), so
/// unlike `fs.read` it is not wrapped in `spawn_blocking`: the future runs
/// straight inside the operation, though its `load_language_at_path` step still
/// blocks a tokio worker.
pub fn load_parser<'js>(
  ctx: Ctx<'js>,
  options: Opt<Value<'js>>,
) -> JsResult<Promise<'js>> {
  let req = grammar_request(&ctx, options.0)?;
  let syntax_manager = state(&ctx)?.borrow().editor.syntax_manager.clone();

  spawn_simple_op(&ctx, "syn.loadParser", OpKind::Detached, async move {
    syntax::async_load_syntax_grammar(syntax_manager, &req)
      .await
      .map(|metainfo| grammar_names(&metainfo))
  })
}

/// Installs the `syn_*` built-ins on `internal`.
pub fn install<'js>(ctx: &Ctx<'js>, internal: &Object<'js>) -> JsResult<()> {
  set_function_to(ctx, internal, "syn_list_parsers", list_parsers)?;
  set_function_to(
    ctx,
    internal,
    "syn_get_parser_metadata",
    get_parser_metadata,
  )?;
  set_function_to(ctx, internal, "syn_load_parser_sync", load_parser_sync)?;
  set_function_to(ctx, internal, "syn_load_parser", load_parser)?;
  Ok(())
}
