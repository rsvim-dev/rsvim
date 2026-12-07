use crate::js::converter::array_buffer_to_vec;
use crate::js::converter::compact_string_from_js;
use crate::js::converter::lossy_string_from_js;
use crate::js::converter::vec_to_array_buffer;
use crate::tests::log::init as test_log_init;
use compact_str::CompactString;
use rquickjs::Context;
use rquickjs::Ctx;
use rquickjs::IntoJs;
use rquickjs::Runtime;
use rquickjs::String as JsString;

fn with_ctx<R>(f: impl FnOnce(Ctx<'_>) -> R) -> R {
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  ctx.with(f)
}

#[test]
#[cfg_attr(miri, ignore)]
fn array_buffer_round_trip() {
  test_log_init();
  with_ctx(|ctx| {
    let bytes = b"rsvim".to_vec();
    let buffer = vec_to_array_buffer(ctx.clone(), bytes.clone()).unwrap();
    let back = array_buffer_to_vec(&ctx, buffer.into_value()).unwrap();
    assert_eq!(back, bytes);
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn compact_string_comes_back() {
  test_log_init();
  with_ctx(|ctx| {
    let js = "rsvim".into_js(&ctx).unwrap();
    let back = compact_string_from_js(&ctx, js).unwrap();
    assert_eq!(back, CompactString::from("rsvim"));
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn lone_surrogate_becomes_replacement() {
  test_log_init();
  with_ctx(|ctx| {
    let js: JsString = ctx.eval(r#""a\uD800b""#).unwrap();
    let back = lossy_string_from_js(js).unwrap();
    assert_eq!(back, "a\u{FFFD}b");
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn well_formed_string_is_kept() {
  test_log_init();
  with_ctx(|ctx| {
    let js: JsString = ctx.eval(r#""\uD83D\uDE00\u00b1""#).unwrap();
    let back = lossy_string_from_js(js).unwrap();
    assert_eq!(back, "\u{1F600}\u{00b1}");
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn non_array_buffer_is_rejected() {
  test_log_init();
  with_ctx(|ctx| {
    let value = 42i32.into_js(&ctx).unwrap();
    assert!(array_buffer_to_vec(&ctx, value).is_err());
  });
}
