//! `TextEncoder` and `TextDecoder` — the encoding half of the web globals.
//!
//! The timer half of the web globals (`setTimeout`/`setInterval`) lives in
//! [`crate::js::binding::timer`].

use crate::js::binding::set_function_to;
use crate::js::converter::copy_into_typed_array;
use crate::js::converter::lossy_string_from_js;
use crate::js::converter::typed_array_byte_len;
use encoding_rs::CoderResult;
use encoding_rs::Decoder;
use encoding_rs::DecoderResult;
use encoding_rs::Encoding;
use rquickjs::Class;
use rquickjs::Coerced;
use rquickjs::Constructor;
use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::JsLifetime;
use rquickjs::Object;
use rquickjs::Result as JsResult;
use rquickjs::String as JsString;
use rquickjs::TypedArray;
use rquickjs::class::Trace;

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
/// Returns the canonical lowercase encoding name, or `None` for unknown labels
/// and labels that map to `replacement`.
pub fn encoding_name_from_label(label: Coerced<String>) -> Option<String> {
  Encoding::for_label_no_replacement(label.0.as_bytes())
    .map(|encoding| encoding.name().to_ascii_lowercase())
}

fn create_decoder(label: &str, ignore_bom: bool) -> JsResult<Decoder> {
  let encoding = Encoding::for_label_no_replacement(label.as_bytes())
    .ok_or_else(|| {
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

/// Throws the `TypeError` a fatal decoder reports for malformed input.
///
/// Matches Node.js: the error carries `code: "ERR_ENCODING_INVALID_ENCODED_DATA"`
/// and names the encoding by its canonical lowercase name, the same name the
/// `TextDecoder.encoding` getter returns.
fn throw_invalid_encoded_data(
  ctx: &Ctx<'_>,
  encoding: &'static Encoding,
) -> rquickjs::Error {
  let message = format!(
    "The encoded data was not valid for encoding {}",
    encoding.name().to_ascii_lowercase()
  );
  let error = ctx
    .globals()
    .get::<_, Constructor>("TypeError")
    .and_then(|ctor| ctor.construct::<_, Object>((message,)))
    .and_then(|error| {
      error.set("code", "ERR_ENCODING_INVALID_ENCODED_DATA")?;
      Ok(error)
    });
  match error {
    Ok(error) => ctx.throw(error.into_value()),
    Err(err) => err,
  }
}

/// Why decoding a chunk failed, reported once the input is no longer borrowed.
enum DecodeError {
  /// The worst-case output size overflows `usize`.
  TooLarge,
  /// The output buffer was too small, which the worst-case sizing rules out.
  OutputFull,
  /// A fatal decoder met malformed input.
  Malformed,
}

/// Decodes `data` straight into UTF-8.
///
/// The output is sized for the worst case up front: `decode_to_string*` treat
/// the `String`'s capacity as the output limit and never grow it. Fatal
/// decoders reject malformed input, lenient ones substitute U+FFFD.
fn decode_to_string(
  decoder: &mut Decoder,
  data: &[u8],
  fatal: bool,
  stream: bool,
) -> Result<String, DecodeError> {
  let max_len = if fatal {
    decoder.max_utf8_buffer_length_without_replacement(data.len())
  } else {
    decoder.max_utf8_buffer_length(data.len())
  };
  let mut text = String::with_capacity(max_len.ok_or(DecodeError::TooLarge)?);

  if fatal {
    let (result, _read) =
      decoder.decode_to_string_without_replacement(data, &mut text, !stream);
    match result {
      DecoderResult::InputEmpty => Ok(text),
      DecoderResult::OutputFull => Err(DecodeError::OutputFull),
      DecoderResult::Malformed(_, _) => Err(DecodeError::Malformed),
    }
  } else {
    let (result, _read, _had_errors) =
      decoder.decode_to_string(data, &mut text, !stream);
    match result {
      CoderResult::InputEmpty => Ok(text),
      CoderResult::OutputFull => Err(DecodeError::OutputFull),
    }
  }
}

/// Shared body of the two decode entry points.
///
/// Reads the bytes `data` covers in place rather than copying them out first.
fn decode<'js>(
  ctx: &Ctx<'js>,
  decoder: &mut Decoder,
  data: &TypedArray<'js, u8>,
  fatal: bool,
  stream: bool,
) -> JsResult<JsString<'js>> {
  // SAFETY: only `decode_to_string` reads the slice, and it is plain Rust:
  // no javascript runs while the slice is borrowed, so the buffer cannot be
  // detached, resized or written underneath it. The borrow ends before
  // anything is created in the engine — even throwing an error can run
  // script, since it calls the global `TypeError`.
  let Some(bytes) = (unsafe { data.as_bytes() }) else {
    return Err(Exception::throw_type(ctx, "decode: detached buffer"));
  };
  match decode_to_string(decoder, bytes, fatal, stream) {
    Ok(text) => JsString::from_str(ctx.clone(), &text),
    Err(DecodeError::TooLarge) => {
      Err(Exception::throw_range(ctx, "input too large"))
    }
    Err(DecodeError::OutputFull) => {
      Err(Exception::throw_type(ctx, "output buffer too small"))
    }
    Err(DecodeError::Malformed) => {
      Err(throw_invalid_encoded_data(ctx, decoder.encoding()))
    }
  }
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
  let mut decoder = create_decoder(&label.0, ignore_bom)?;
  decode(&ctx, &mut decoder, &data, fatal, false)
}

/// Native state owned by the JavaScript `TextDecoder` during a stream.
#[derive(Trace, JsLifetime)]
#[rquickjs::class]
struct StreamDecoder {
  #[qjs(skip_trace)]
  decoder: Option<Decoder>,
}

fn encoding_create_stream_decoder<'js>(
  ctx: Ctx<'js>,
  label: Coerced<String>,
  ignore_bom: bool,
) -> JsResult<Class<'js, StreamDecoder>> {
  let decoder = create_decoder(&label.0, ignore_bom)?;
  Class::instance(
    ctx,
    StreamDecoder {
      decoder: Some(decoder),
    },
  )
}

/// Continues the stream and releases its state on the final decode.
fn encoding_decode_stream<'js>(
  ctx: Ctx<'js>,
  data: TypedArray<'js, u8>,
  handle: Class<'js, StreamDecoder>,
  fatal: bool,
  stream: bool,
) -> JsResult<JsString<'js>> {
  let mut state = handle.try_borrow_mut()?;
  let decoder = state
    .decoder
    .as_mut()
    .ok_or_else(|| Exception::throw_type(&ctx, "decode: stream has ended"))?;
  let result = decode(&ctx, decoder, &data, fatal, stream);
  if !stream {
    state.decoder = None;
  }
  result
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
  Ok(())
}
