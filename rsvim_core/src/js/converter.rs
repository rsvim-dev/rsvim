//! Conversions between Rust and javascript values.
//!
//! Most of the v8 `converter.rs` (510 lines) has no counterpart here: `rquickjs`
//! already implements `IntoJs` / `FromJs` for `String`, the numeric types,
//! `bool`, `Option<T>`, `Vec<T>` and the object/array/`ArrayBuffer` handles. What
//! is left is the handful of rsvim types that need a decision about how they
//! cross the boundary.
//!
//! rsvim's own string type is `CompactString`, which is a foreign type, so the
//! orpan rule forbids `impl IntoJs for CompactString` here. Plain functions do
//! the job instead, and the bindings are expected to declare `String` /
//! `Coerced<String>` parameters and convert at the call site.

use compact_str::CompactString;
use rquickjs::ArrayBuffer;
use rquickjs::Ctx;
use rquickjs::FromJs;
use rquickjs::Result as JsResult;
use rquickjs::Value;

/// Borrows the bytes of an `ArrayBuffer` as a `Vec<u8>`.
///
/// This copies. `ArrayBuffer::as_bytes` hands out a borrowed slice, but the
/// bytes are about to be handed to a background task that will outlive the
/// scope, so the copy is mandatory rather than wasteful.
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

/// Moves `bytes` into a fresh `ArrayBuffer`.
pub fn vec_to_array_buffer<'js>(
  ctx: Ctx<'js>,
  bytes: Vec<u8>,
) -> JsResult<ArrayBuffer<'js>> {
  ArrayBuffer::new(ctx, bytes)
}

/// Copies as much of `src` as fits into `buffer`, from its start, and returns
/// how many bytes that was. `None` means the buffer is detached.
///
/// The bound is the buffer's length *now*, not whatever it was when the caller
/// looked: a buffer that was resized in between cannot be overrun. Every
/// binding that writes into a caller's buffer (`fs.read`, `encodeInto`) goes
/// through here, so this is the one place that needs the `unsafe`.
pub fn copy_into_array_buffer(
  buffer: &ArrayBuffer<'_>,
  src: &[u8],
) -> Option<usize> {
  let raw = buffer.as_raw()?;
  let n = src.len().min(raw.len());
  // SAFETY: `as_raw` hands back the backing store of a live array buffer, `n`
  // is within it, and nothing else touches the engine before the copy
  // finishes -- javascript only runs on the thread that is in here.
  unsafe {
    std::ptr::copy_nonoverlapping(src.as_ptr(), raw.as_ptr() as *mut u8, n)
  };
  Some(n)
}

/// `CompactString` from a javascript value.
pub fn compact_string_from_js<'js>(
  ctx: &Ctx<'js>,
  value: Value<'js>,
) -> JsResult<CompactString> {
  let s = String::from_js(ctx, value)?;
  Ok(CompactString::from(s))
}
