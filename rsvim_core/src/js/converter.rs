//! Conversions between Rust and javascript values.
//!
//! `rquickjs` already implements `IntoJs` / `FromJs` for `String`, the numeric
//! types, `bool`, `Option<T>`, `Vec<T>` and the object/array/`ArrayBuffer` /
//! `TypedArray` handles. What is left is the handful of rsvim types that need
//! a decision about how they cross the boundary.
//!
//! rsvim's own string type is `CompactString`, which is a foreign type, so the
//! orphan rule forbids `impl IntoJs for CompactString` here. Plain functions do
//! the job instead, and the bindings are expected to declare `String` /
//! `Coerced<String>` parameters and convert at the call site.

use compact_str::CompactString;
use rquickjs::ArrayBuffer;
use rquickjs::Ctx;
use rquickjs::FromJs;
use rquickjs::Result as JsResult;
use rquickjs::String as JsString;
use rquickjs::TypedArray;
use rquickjs::Value;
use rquickjs::qjs;
use std::ptr::NonNull;

/// Copies the bytes of an `ArrayBuffer` into a `Vec<u8>`.
///
/// `ArrayBuffer::as_bytes` hands out a borrowed slice, but `fs.write` hands
/// the bytes to a background task that outlives the scope, so it needs an
/// owned copy.
pub fn array_buffer_to_vec<'js>(
  ctx: &Ctx<'js>,
  value: Value<'js>,
) -> JsResult<Vec<u8>> {
  let buffer = ArrayBuffer::from_js(ctx, value)?;
  // SAFETY: the buffer is not shared and lives for the whole call.
  let bytes = unsafe { buffer.as_bytes() }.ok_or_else(|| {
    rquickjs::Exception::throw_type(
      ctx,
      "expected an ArrayBuffer, not a SharedArrayBuffer",
    )
  })?;
  Ok(bytes.to_vec())
}

/// Copies the bytes a `Uint8Array` view covers into a `Vec<u8>`.
///
/// Unlike [`array_buffer_to_vec`], which copies the whole backing buffer, the
/// copy is bounded by the view: only `byteOffset .. byteOffset + byteLength`
/// reaches the caller, the bytes around that window do not. `None` means the
/// view's buffer is detached.
pub fn typed_array_to_vec(typed: &TypedArray<'_, u8>) -> Option<Vec<u8>> {
  // SAFETY: the copy finishes before the engine runs javascript again, so the
  // slice cannot be detached or reallocated underneath it.
  unsafe { typed.as_bytes() }.map(<[u8]>::to_vec)
}

/// Moves `bytes` into a fresh `ArrayBuffer`.
pub fn vec_to_array_buffer<'js>(
  ctx: Ctx<'js>,
  bytes: Vec<u8>,
) -> JsResult<ArrayBuffer<'js>> {
  ArrayBuffer::new(ctx, bytes)
}

/// Copies as much of `src` as fits into `buffer`, from its start, and returns
/// how many bytes that was. `None` means the buffer is detached.
pub fn copy_into_array_buffer(
  buffer: &ArrayBuffer<'_>,
  src: &[u8],
) -> Option<usize> {
  Some(copy_into_raw(buffer.as_raw()?, src))
}

/// Byte length of the window `typed` covers. `None` means the view's buffer
/// is detached.
///
/// Reads the same raw view as [`copy_into_typed_array`], so the capacity a
/// caller measures and the bytes that are then written cannot disagree.
pub fn typed_array_byte_len(typed: &TypedArray<'_, u8>) -> Option<usize> {
  Some(typed.as_raw()?.len())
}

/// Copies as much of `src` as fits into `typed`, from the start of the view,
/// and returns how many bytes that was. `None` means the view's buffer is
/// detached.
///
/// A raw `ArrayBuffer` only bounds *how much* is written; a view also bounds
/// *where*: the bytes go inside the view's own `byteOffset` / `byteLength`
/// window and the bytes around it are left alone.
pub fn copy_into_typed_array(
  typed: &TypedArray<'_, u8>,
  src: &[u8],
) -> Option<usize> {
  Some(copy_into_raw(typed.as_raw()?, src))
}

/// Shared tail of the two writers above.
///
/// The bound is the buffer's length *now*, not whatever it was when the caller
/// looked: a buffer that was resized in between cannot be overrun. Every
/// binding that writes into a caller's buffer (`fs.read`, `encodeInto`) goes
/// through here, so this is the one place that needs the `unsafe`.
fn copy_into_raw(raw: NonNull<[u8]>, src: &[u8]) -> usize {
  let n = src.len().min(raw.len());
  // SAFETY: `raw` is the backing store of a live array buffer, `n` is within
  // it, and nothing else touches the engine before the copy finishes --
  // javascript only runs on the thread that is in here.
  unsafe {
    std::ptr::copy_nonoverlapping(src.as_ptr(), raw.as_ptr() as *mut u8, n)
  };
  n
}

/// `CompactString` from a javascript value.
pub fn compact_string_from_js<'js>(
  ctx: &Ctx<'js>,
  value: Value<'js>,
) -> JsResult<CompactString> {
  let s = String::from_js(ctx, value)?;
  Ok(CompactString::from(s))
}

/// Reads a javascript string as Rust text, replacing every unpaired surrogate
/// with U+FFFD, the way the encoding standard's USVString conversion does.
///
/// QuickJS stores strings as WTF-8, so a lone surrogate is a three-byte
/// sequence that is not valid UTF-8 and that [`JsString::to_string`] rejects.
/// The UTF-16 view of the same string keeps the code unit, and
/// `String::from_utf16_lossy` turns exactly that one unit into U+FFFD while
/// leaving valid pairs alone.
///
/// Well-formed strings take the strict path: answering the UTF-16 question
/// widens an 8-bit string and allocates, and they are the common case.
pub fn lossy_string_from_js<'js>(string: JsString<'js>) -> JsResult<String> {
  match string.to_string() {
    Ok(text) => return Ok(text),
    // A lone surrogate is the only way a javascript string fails the strict
    // conversion; anything else is an engine failure worth reporting as is.
    Err(rquickjs::Error::Utf8(_)) => {}
    Err(err) => return Err(err),
  }

  let ctx = string.ctx();
  let mut len: qjs::size_t = 0;
  // SAFETY: `string` belongs to `ctx`; the UTF-16 buffer is engine memory and
  // stays valid until javascript runs again.
  let ptr = unsafe {
    qjs::JS_ToCStringLenUTF16(ctx.as_raw().as_ptr(), &mut len, string.as_raw())
  };
  if ptr.is_null() {
    // The engine left a pending exception, e.g. out of memory.
    return Err(rquickjs::Error::Exception);
  }
  // SAFETY: `ptr` points at `len` UTF-16 code units and nothing runs
  // javascript before the copy is done.
  let units = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
  let text = String::from_utf16_lossy(units);
  // SAFETY: `ptr` comes from `JS_ToCStringLenUTF16`; it is freed exactly once.
  unsafe { qjs::JS_FreeCStringUTF16(ctx.as_raw().as_ptr(), ptr) };
  Ok(text)
}
