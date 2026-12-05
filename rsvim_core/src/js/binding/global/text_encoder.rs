//! `TextEncoder` and `TextDecoder` — the encoding half of the web globals.
//!
//! The timer half of the web globals (`setTimeout`/`setInterval`) lives in
//! [`crate::js::binding::timer`].

use crate::js::binding::set_function_to;
use crate::js::converter::copy_into_typed_array;
use crate::js::converter::lossy_string_from_js;
use crate::js::converter::typed_array_byte_len;
use crate::js::converter::typed_array_to_vec;
use crate::js::resource::Resource;
use crate::js::resource::ResourceId;
use crate::js::state;
use crate::prelude::*;
use encoding_rs::CoderResult;
use encoding_rs::Decoder;
use encoding_rs::DecoderResult;
use encoding_rs::Encoding;
use rquickjs::Coerced;
use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::Object;
use rquickjs::Result as JsResult;
use rquickjs::String as JsString;
use rquickjs::TypedArray;

/// `TextEncoder.encode(string)`.
///
/// Returns a `Uint8Array`, which javascript sees as an array of bytes — not an
/// `ArrayBuffer`. `00__web.min.js` returns it from `TextEncoder.encode`
/// unchanged.
///
/// An unpaired surrogate cannot be encoded, so it becomes U+FFFD, the way the
/// standard's USVString conversion requires.
pub fn encoding_encode<'js>(
  ctx: Ctx<'js>,
  payload: JsString<'js>,
) -> JsResult<TypedArray<'js, u8>> {
  let text = lossy_string_from_js(payload)?;
  TypedArray::new(ctx, text.into_bytes())
}

/// `TextEncoder.encodeInto(string, uint8array)`.
///
/// Writes as many whole characters as fit into the destination view and reports
/// both counts, per the encoding standard: `read` counts the UTF-16 code units
/// taken from the source, `written` the UTF-8 bytes produced. The view, not its
/// backing buffer, is the destination: a `Uint8Array` created with a
/// `byteOffset` receives the bytes at that offset and the bytes around it are
/// left alone.
///
/// An unpaired surrogate is encoded as U+FFFD and counts as one UTF-16 code
/// unit read, so `read` still tracks the source string's length.
pub fn encoding_encode_into<'js>(
  ctx: Ctx<'js>,
  payload: JsString<'js>,
  dest: TypedArray<'js, u8>,
) -> JsResult<Object<'js>> {
  let text = lossy_string_from_js(payload)?;
  let cap = typed_array_byte_len(&dest).ok_or_else(|| {
    Exception::throw_type(&ctx, "encodeInto: detached buffer")
  })?;

  let (read, written) = encode_into_counts(&text, cap);
  // `written` ends on a character boundary, so the slice never splits a
  // character.
  let copied = copy_into_typed_array(&dest, &text.as_bytes()[..written])
    .ok_or_else(|| {
      Exception::throw_type(&ctx, "encodeInto: detached buffer")
    })?;
  debug_assert_eq!(copied, written);

  let result = Object::new(ctx.clone())?;
  result.set("read", read)?;
  result.set("written", written)?;
  Ok(result)
}

/// How much of `text` fits into `cap` bytes, per `encodeInto`.
///
/// Returns the UTF-16 code units read from `text` and the UTF-8 bytes written.
/// Only whole characters are counted: a character that does not fit in the
/// remaining space is left out entirely, so neither half a UTF-8 sequence nor
/// half a surrogate pair can be written.
fn encode_into_counts(text: &str, cap: usize) -> (usize, usize) {
  let mut read = 0;
  let mut written = 0;
  for ch in text.chars() {
    let len = ch.len_utf8();
    if written + len > cap {
      break;
    }
    written += len;
    read += ch.len_utf16();
  }
  (read, written)
}

/// `TextDecoder`'s encoding label lookup.
///
/// Returns the canonical name the label maps to, or `None` when the label is
/// unknown. The name is lowercased: encoding_rs spells them like `UTF-16LE` or
/// `Shift_JIS`, while the encoding standard uses `utf-16le` and `shift_jis`.
pub fn encoding_name_from_label(label: Coerced<String>) -> Option<String> {
  Encoding::for_label(label.0.as_bytes())
    .map(|encoding| encoding.name().to_ascii_lowercase())
}

fn create_decoder(label: &str, ignore_bom: bool) -> JsResult<Decoder> {
  let encoding = Encoding::for_label(label.as_bytes()).ok_or_else(|| {
    rquickjs::Error::new_from_js_message(
      "string",
      "encoding label",
      "unknown encoding",
    )
  })?;
  Ok(if ignore_bom {
    encoding.new_decoder_without_bom_handling()
  } else {
    encoding.new_decoder_with_bom_removal()
  })
}

/// Shared body of the two decode entry points: fatal decoders reject malformed
/// input, lenient ones substitute.
fn decode<'js>(
  ctx: &Ctx<'js>,
  decoder: &mut Decoder,
  data: &[u8],
  fatal: bool,
  stream: bool,
) -> JsResult<JsString<'js>> {
  let Some(max_len) = decoder.max_utf16_buffer_length(data.len()) else {
    return Err(Exception::throw_range(ctx, "input too large"));
  };
  let mut out = vec![0u16; max_len];

  if fatal {
    let (result, _read, written) =
      decoder.decode_to_utf16_without_replacement(data, &mut out, !stream);
    match result {
      DecoderResult::InputEmpty => {}
      DecoderResult::OutputFull => {
        return Err(Exception::throw_type(ctx, "output buffer too small"));
      }
      DecoderResult::Malformed(_, _) => {
        return Err(Exception::throw_type(ctx, "malformed input"));
      }
    }
    out.truncate(written);
  } else {
    let (result, _read, written, _had_errors) =
      decoder.decode_to_utf16(data, &mut out, !stream);
    match result {
      CoderResult::InputEmpty => {}
      CoderResult::OutputFull => {
        return Err(Exception::throw_type(ctx, "output buffer too small"));
      }
    }
    out.truncate(written);
  }

  // `String::from_str` only takes UTF-8, and the decoder produces UTF-16.
  // Round-tripping through `String::from_utf16` is safe because the decoder's
  // output is always valid UTF-16.
  let text = std::string::String::from_utf16(&out).map_err(|_| {
    Exception::throw_type(ctx, "decoder produced invalid utf-16")
  })?;
  JsString::from_str(ctx.clone(), &text)
}

/// `TextDecoder.decode(view, label, fatal, ignoreBom)` — one-shot decoding.
///
/// `data` is the exact `Uint8Array` window to decode; it is from the caller's
/// `ArrayBuffer`, typed array or `DataView`, so only the bytes that window
/// covers reach the decoder.
pub fn encoding_decode_single<'js>(
  ctx: Ctx<'js>,
  data: TypedArray<'js, u8>,
  label: Coerced<String>,
  fatal: bool,
  ignore_bom: bool,
) -> JsResult<JsString<'js>> {
  let bytes = typed_array_to_vec(&data)
    .ok_or_else(|| Exception::throw_type(&ctx, "decode: detached buffer"))?;
  let mut decoder = create_decoder(&label.0, ignore_bom)?;
  decode(&ctx, &mut decoder, &bytes, fatal, false)
}

/// `new TextDecoder().decode(..., {stream: true})` — allocates a decoder and
/// returns its resource id.
pub fn encoding_create_stream_decoder(
  ctx: Ctx<'_>,
  label: Coerced<String>,
  ignore_bom: bool,
) -> JsResult<i32> {
  let decoder = create_decoder(&label.0, ignore_bom)?;
  let state = state(&ctx)?;
  let table = state.borrow().editor.resource_table.clone();
  let rid = lock!(table).add_text_decoder(decoder);
  Ok(rid.into())
}

/// Continues a streaming decode with the decoder allocated above.
pub fn encoding_decode_stream<'js>(
  ctx: Ctx<'js>,
  data: TypedArray<'js, u8>,
  decoder_rid: Coerced<i32>,
  fatal: bool,
  stream: bool,
) -> JsResult<JsString<'js>> {
  let bytes = typed_array_to_vec(&data)
    .ok_or_else(|| Exception::throw_type(&ctx, "decode: detached buffer"))?;
  let rid = ResourceId::from(decoder_rid.0);
  let state = state(&ctx)?;
  let table = state.borrow().editor.resource_table.clone();
  let handle = lock!(table).get(&rid).cloned().ok_or_else(|| {
    Exception::throw_type(&ctx, "unknown text decoder handle")
  })?;
  match handle {
    Resource::TextDecoder(res) => {
      let decoder = res.data();
      let mut decoder = lock!(decoder);
      decode(&ctx, &mut decoder, &bytes, fatal, stream)
    }
    _ => Err(Exception::throw_type(&ctx, "handle is not a text decoder")),
  }
}

/// Frees a streaming decoder.
pub fn encoding_close_stream_decoder(
  ctx: Ctx<'_>,
  decoder_rid: Coerced<i32>,
) -> JsResult<()> {
  let rid = ResourceId::from(decoder_rid.0);
  let state = state(&ctx)?;
  let table = state.borrow().editor.resource_table.clone();
  let _ = lock!(table).remove(&rid);
  Ok(())
}

/// Installs the `TextEncoder`/`TextDecoder` bindings.
pub fn install<'js>(ctx: &Ctx<'js>, internal: &Object<'js>) -> JsResult<()> {
  set_function_to(ctx, internal, "global_encoding_encode", encoding_encode)?;
  set_function_to(
    ctx,
    internal,
    "global_encoding_encode_into",
    encoding_encode_into,
  )?;
  set_function_to(
    ctx,
    internal,
    "global_encoding_name_from_label",
    encoding_name_from_label,
  )?;
  set_function_to(
    ctx,
    internal,
    "global_encoding_decode_single",
    encoding_decode_single,
  )?;
  set_function_to(
    ctx,
    internal,
    "global_encoding_create_stream_decoder",
    encoding_create_stream_decoder,
  )?;
  set_function_to(
    ctx,
    internal,
    "global_encoding_decode_stream",
    encoding_decode_stream,
  )?;
  set_function_to(
    ctx,
    internal,
    "global_encoding_close_stream_decoder",
    encoding_close_stream_decoder,
  )?;
  Ok(())
}
