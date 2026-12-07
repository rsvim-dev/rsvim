//! APIs for the `opt` module.
//!
//! Every function here is a plain getter or setter over `Editor` state. A
//! getter returns its value, a setter returns `()`; `rquickjs` checks
//! parameters against the signature before calling.
//!
//! Numeric and string arguments are taken as `Coerced<T>`, which performs the
//! `JS_ToInt32` / `JS_ToString` step.

use crate::buf::opt::FileEncodingOption;
use crate::buf::opt::FileFormatOption;
use crate::js::binding::set_function_to;
use crate::js::state;
use crate::prelude::*;
use compact_str::ToCompactString;
use rquickjs::Coerced;
use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::Object;
use rquickjs::Result as JsResult;

/// `opt.wrap` getter.
pub fn get_wrap<'js>(ctx: Ctx<'js>) -> JsResult<bool> {
  let state = state(&ctx)?;
  let tree = state.borrow().editor.tree.clone();
  let tree = lock!(tree);
  let value = tree.global_local_options().wrap();
  trace!("get_wrap: {:?}", value);
  Ok(value)
}

/// `opt.wrap` setter.
pub fn set_wrap<'js>(ctx: Ctx<'js>, value: bool) -> JsResult<()> {
  trace!("set_wrap: {:?}", value);
  let state = state(&ctx)?;
  let tree = state.borrow().editor.tree.clone();
  let mut tree = lock!(tree);
  tree.global_local_options_mut().set_wrap(value);
  Ok(())
}

/// `opt.lineBreak` getter.
pub fn get_line_break<'js>(ctx: Ctx<'js>) -> JsResult<bool> {
  let state = state(&ctx)?;
  let tree = state.borrow().editor.tree.clone();
  let tree = lock!(tree);
  let value = tree.global_local_options().line_break();
  trace!("get_line_break: {:?}", value);
  Ok(value)
}

/// `opt.lineBreak` setter.
pub fn set_line_break<'js>(ctx: Ctx<'js>, value: bool) -> JsResult<()> {
  trace!("set_line_break: {:?}", value);
  let state = state(&ctx)?;
  let tree = state.borrow().editor.tree.clone();
  let mut tree = lock!(tree);
  tree.global_local_options_mut().set_line_break(value);
  Ok(())
}

/// `opt.tabStop` getter.
pub fn get_tab_stop<'js>(ctx: Ctx<'js>) -> JsResult<u32> {
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let buffer_manager = lock!(buffer_manager);
  let value = buffer_manager.global_local_options().tab_stop();
  trace!("get_tab_stop: {:?}", value);
  Ok(value as u32)
}

/// `opt.tabStop` setter.
pub fn set_tab_stop<'js>(ctx: Ctx<'js>, value: Coerced<i32>) -> JsResult<()> {
  let value = value.0;
  trace!("set_tab_stop: {:?}", value);
  if !(0..=u8::MAX as i32).contains(&value) {
    return Err(Exception::throw_range(
      &ctx,
      &format!("setTabStop: out of range: {}", value),
    ));
  }
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let mut buffer_manager = lock!(buffer_manager);
  buffer_manager
    .global_local_options_mut()
    .set_tab_stop(value as u8);
  Ok(())
}

/// `opt.expandTab` getter.
pub fn get_expand_tab<'js>(ctx: Ctx<'js>) -> JsResult<bool> {
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let buffer_manager = lock!(buffer_manager);
  let value = buffer_manager.global_local_options().expand_tab();
  trace!("get_expand_tab: {:?}", value);
  Ok(value)
}

/// `opt.expandTab` setter.
pub fn set_expand_tab<'js>(ctx: Ctx<'js>, value: bool) -> JsResult<()> {
  trace!("set_expand_tab: {:?}", value);
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let mut buffer_manager = lock!(buffer_manager);
  buffer_manager
    .global_local_options_mut()
    .set_expand_tab(value);
  Ok(())
}

/// `opt.shiftWidth` getter.
pub fn get_shift_width<'js>(ctx: Ctx<'js>) -> JsResult<u32> {
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let buffer_manager = lock!(buffer_manager);
  let value = buffer_manager.global_local_options().shift_width();
  trace!("get_shift_width: {:?}", value);
  Ok(value as u32)
}

/// `opt.shiftWidth` setter.
pub fn set_shift_width<'js>(
  ctx: Ctx<'js>,
  value: Coerced<i32>,
) -> JsResult<()> {
  let value = value.0;
  trace!("set_shift_width: {:?}", value);
  if !(0..=u8::MAX as i32).contains(&value) {
    return Err(Exception::throw_range(
      &ctx,
      &format!("setShiftWidth: out of range: {}", value),
    ));
  }
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let mut buffer_manager = lock!(buffer_manager);
  buffer_manager
    .global_local_options_mut()
    .set_shift_width(value as u8);
  Ok(())
}

/// `opt.fileEncoding` getter.
pub fn get_file_encoding<'js>(ctx: Ctx<'js>) -> JsResult<String> {
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let buffer_manager = lock!(buffer_manager);
  let value = buffer_manager.global_local_options().file_encoding();
  trace!("get_file_encoding: {:?}", value);
  Ok(value.to_compact_string().to_string())
}

/// `opt.fileEncoding` setter.
pub fn set_file_encoding<'js>(
  ctx: Ctx<'js>,
  value: Coerced<String>,
) -> JsResult<()> {
  // Lowercase before matching, so the js side may pass any casing.
  let value = value.0.to_lowercase();
  trace!("set_file_encoding: {:?}", value);
  let value = FileEncodingOption::try_from(value.as_str()).map_err(|_| {
    Exception::throw_range(
      &ctx,
      &format!("setFileEncoding: unknown encoding {:?}", value),
    )
  })?;
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let mut buffer_manager = lock!(buffer_manager);
  buffer_manager
    .global_local_options_mut()
    .set_file_encoding(value);
  Ok(())
}

/// `opt.fileFormat` getter.
pub fn get_file_format<'js>(ctx: Ctx<'js>) -> JsResult<String> {
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let buffer_manager = lock!(buffer_manager);
  let value = buffer_manager.global_local_options().file_format();
  trace!("get_file_format: {:?}", value);
  Ok(value.to_string())
}

/// `opt.fileFormat` setter.
pub fn set_file_format<'js>(
  ctx: Ctx<'js>,
  value: Coerced<String>,
) -> JsResult<()> {
  let value = value.0.to_lowercase();
  trace!("set_file_format: {:?}", value);
  let value = FileFormatOption::try_from(value.as_str()).map_err(|_| {
    Exception::throw_range(
      &ctx,
      &format!("setFileFormat: unknown format {:?}", value),
    )
  })?;
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let mut buffer_manager = lock!(buffer_manager);
  buffer_manager
    .global_local_options_mut()
    .set_file_format(value);
  Ok(())
}

/// `opt.fixEndOfLine` getter.
pub fn get_fix_end_of_line<'js>(ctx: Ctx<'js>) -> JsResult<bool> {
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let buffer_manager = lock!(buffer_manager);
  let value = buffer_manager.global_local_options().fix_end_of_line();
  trace!("get_fix_end_of_line: {:?}", value);
  Ok(value)
}

/// `opt.fixEndOfLine` setter.
pub fn set_fix_end_of_line<'js>(ctx: Ctx<'js>, value: bool) -> JsResult<()> {
  trace!("set_fix_end_of_line: {:?}", value);
  let state = state(&ctx)?;
  let buffer_manager = state.borrow().editor.buffer_manager.clone();
  let mut buffer_manager = lock!(buffer_manager);
  buffer_manager
    .global_local_options_mut()
    .set_fix_end_of_line(value);
  Ok(())
}

/// `opt.syntaxParserLibPath` getter.
pub fn get_syntax_parser_lib_path<'js>(ctx: Ctx<'js>) -> JsResult<String> {
  let state = state(&ctx)?;
  let syntax_manager = state.borrow().editor.syntax_manager.clone();
  let syntax_manager = lock!(syntax_manager);
  let value = syntax_manager
    .loader()
    .treesitter_parser_lib_path()
    .to_string_lossy()
    .to_string();
  trace!("get_syntax_parser_lib_path: {:?}", value);
  Ok(value)
}

/// `opt.syntaxParserLibPath` setter.
pub fn set_syntax_parser_lib_path<'js>(
  ctx: Ctx<'js>,
  value: Coerced<String>,
) -> JsResult<()> {
  let value = value.0;
  trace!("set_syntax_parser_lib_path: {:?}", value);
  let state = state(&ctx)?;
  let syntax_manager = state.borrow().editor.syntax_manager.clone();
  let syntax_manager = lock!(syntax_manager);
  syntax_manager
    .loader()
    .set_treesitter_parser_lib_path(Path::new(&value).to_path_buf());
  Ok(())
}

/// Installs the `opt_*` built-ins on `internal`.
pub fn install<'js>(ctx: &Ctx<'js>, internal: &Object<'js>) -> JsResult<()> {
  set_function_to(ctx, internal, "opt_get_wrap", get_wrap)?;
  set_function_to(ctx, internal, "opt_set_wrap", set_wrap)?;
  set_function_to(ctx, internal, "opt_get_line_break", get_line_break)?;
  set_function_to(ctx, internal, "opt_set_line_break", set_line_break)?;
  set_function_to(ctx, internal, "opt_get_tab_stop", get_tab_stop)?;
  set_function_to(ctx, internal, "opt_set_tab_stop", set_tab_stop)?;
  set_function_to(ctx, internal, "opt_get_expand_tab", get_expand_tab)?;
  set_function_to(ctx, internal, "opt_set_expand_tab", set_expand_tab)?;
  set_function_to(ctx, internal, "opt_get_shift_width", get_shift_width)?;
  set_function_to(ctx, internal, "opt_set_shift_width", set_shift_width)?;
  set_function_to(ctx, internal, "opt_get_file_encoding", get_file_encoding)?;
  set_function_to(ctx, internal, "opt_set_file_encoding", set_file_encoding)?;
  set_function_to(ctx, internal, "opt_get_file_format", get_file_format)?;
  set_function_to(ctx, internal, "opt_set_file_format", set_file_format)?;
  set_function_to(
    ctx,
    internal,
    "opt_get_fix_end_of_line",
    get_fix_end_of_line,
  )?;
  set_function_to(
    ctx,
    internal,
    "opt_set_fix_end_of_line",
    set_fix_end_of_line,
  )?;
  set_function_to(
    ctx,
    internal,
    "opt_get_syntax_parser_lib_path",
    get_syntax_parser_lib_path,
  )?;
  set_function_to(
    ctx,
    internal,
    "opt_set_syntax_parser_lib_path",
    set_syntax_parser_lib_path,
  )?;
  Ok(())
}
