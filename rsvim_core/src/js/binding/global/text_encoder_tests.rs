use crate::cli::CliOptions;
use crate::prelude::*;
use crate::tests::evloop::*;
use crate::tests::js::make_js_runtime;
use crate::tests::log::init as test_log_init;
use rquickjs::CatchResultExt;

#[test]
#[cfg_attr(miri, ignore)]
fn test_encode_coerces_input() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    let bytes: Vec<Vec<u8>> = ctx
      .eval(
        r#"
        const encoder = new TextEncoder();
        [
          encoder.encode(123),
          encoder.encode(undefined),
          encoder.encode(),
          encoder.encode({ toString: () => "你好", valueOf: () => 0 }),
          encoder.encode(null),
        ].map(bytes => Array.from(bytes));
        "#,
      )
      .catch(&ctx)
      .unwrap();
    let expected: [&[u8]; 5] = [b"123", b"", b"", "你好".as_bytes(), b"null"];
    assert_eq!(bytes, expected);

    let rejects_symbol: bool = ctx
      .eval(
        r#"
        try {
          encoder.encode(Symbol("input"));
          false;
        } catch (error) {
          error instanceof TypeError;
        }
        "#,
      )
      .catch(&ctx)
      .unwrap();
    assert!(rejects_symbol, "encoding a symbol must throw a TypeError");
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn test_invalid_encoding_arguments() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    ctx
      .eval::<(), _>(
        r#"
        function checkError(name, action, expectedType, expectedCode) {
          try {
            action();
          } catch (error) {
            if (error instanceof expectedType && error.code === expectedCode) {
              return;
            }
            throw new Error(`${name}: got ${error} with code ${error.code}`);
          }
          throw new Error(`${name}: expected an error`);
        }

        const encoder = new TextEncoder();
        const decoder = new TextDecoder();
        const cases = [
          ["encodeInto source", () => encoder.encodeInto(123, new Uint8Array(4))],
          ["encodeInto destination", () => encoder.encodeInto("x", new Int8Array(1))],
          ["encodeInto missing destination", () => encoder.encodeInto("x")],
          ["constructor options", () => new TextDecoder("utf-8", 5)],
          ["decode input", () => decoder.decode("x")],
          ["decode null input", () => decoder.decode(null)],
          ["decode options", () => decoder.decode(undefined, true)],
        ];
        for (const [name, action] of cases) {
          checkError(name, action, TypeError, "ERR_INVALID_ARG_TYPE");
        }

        for (const label of [123, null, "unsupported"]) {
          checkError(`encoding label ${label}`, () => new TextDecoder(label),
            RangeError, "ERR_ENCODING_NOT_SUPPORTED");
        }
        checkError("symbol label", () => new TextDecoder(Symbol()), TypeError, undefined);
        const customLabel = { toString: () => "utf-8" };
        if (new TextDecoder(customLabel).encoding !== "utf-8") {
          throw new Error("expected the encoding label to be converted to a string");
        }
        "#,
      )
      .catch(&ctx)
      .unwrap();
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn test_decoder_coerces_boolean_options() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    ctx
      .eval::<(), _>(
        r#"
        function check(condition, message) {
          if (!condition) throw new Error(message);
        }

        const withBom = Uint8Array.of(0xef, 0xbb, 0xbf, 0x41);
        const malformed = Uint8Array.of(0xff);
        const strict = new TextDecoder("utf-8", { fatal: 1, ignoreBOM: "yes" });
        check(strict.fatal === true && strict.ignoreBOM === true,
          "truthy options should be stored as true");
        check(strict.decode(withBom) === "\uFEFFA", "truthy ignoreBOM should preserve the BOM");

        let error;
        try {
          strict.decode(malformed);
        } catch (caught) {
          error = caught;
        }
        check(error instanceof TypeError, "truthy fatal should reject malformed input");

        const decoder = new TextDecoder("utf-8", { fatal: undefined, ignoreBOM: "" });
        check(decoder.fatal === false && decoder.ignoreBOM === false,
          "falsy options should be stored as false");
        check(decoder.decode(malformed) === "\uFFFD", "falsy fatal should allow replacement");
        check(decoder.decode(withBom) === "A", "falsy ignoreBOM should strip the BOM");

        const lead = Uint8Array.of(0xe4);
        check(decoder.decode(lead, { stream: 1 }) === "", "truthy stream should buffer partial input");
        check(decoder.decode(Uint8Array.of(0xbd, 0xa0), { stream: undefined }) === "你",
          "undefined stream should finish the buffered sequence");
        check(decoder.decode(lead, { stream: 0 }) === "\uFFFD",
          "falsy stream should flush incomplete input");
        "#,
      )
      .catch(&ctx)
      .unwrap();
  });
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_encode1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const encoder = new TextEncoder();
  const s1 = "This is some data";
  const s2 = "你好，世界！";
  const bytes1 = encoder.encode(s1);
  const bytes2 = encoder.encode(s2);

  if (bytes1.byteLength !== 17) {
    cmd.echo(`bytes1 failed, bytesLen:${bytes1.byteLength}`);
  }

  if (bytes2.byteLength !== 18 ) {
    cmd.echo(`bytes2 failed, bytesLen:${bytes2.byteLength}`);
  }

  cmd.echo(`encoding:${encoder.encoding}`);
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "encoding:utf-8");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_encode2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const encoder = new TextEncoder();
  const s1 = "This is some data";
  const s2 = "你好，世界！";
  const buf1 = new Uint8Array(s1.length * 4);
  const buf2 = new Uint8Array(s2.length * 4);
  const res1 = encoder.encodeInto(s1, buf1);
  const res2 = encoder.encodeInto(s2, buf2);

  if (res1.read !== s1.length || res1.written !== 17) {
    cmd.echo(`buf1 failed, res1.read:${res1.read}, res1.written:${res1.written}, s1.length:${s1.length}`);
  }

  if (res2.read !== s2.length || res2.written !== 18) {
    cmd.echo(`buf2 failed, res2.read:${res2.read}, res2.written:${res2.written}, s2.length:${s2.length}`);
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_encode3() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const encoder = new TextEncoder();
  const s1 = "This is some data";
  const s2 = "你好，世界！";
  const buf1 = new Uint8Array(16);
  const buf2 = new Uint8Array(17);
  const res1 = encoder.encodeInto(s1, buf1);
  const res2 = encoder.encodeInto(s2, buf2);

  if (res1.read !== 16 || res1.written !== 16) {
    cmd.echo(`buf1 failed, res1.read:${res1.read}, res1.written:${res1.written}, s1.length:${s1.length}`);
  }

  if (res2.read !== 5 || res2.written !== 15) {
    cmd.echo(`buf2 failed, res2.read:${res2.read}, res2.written:${res2.written}, s2.length:${s2.length}`);
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_encode_into_view() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const encoder = new TextEncoder();

  // The destination is the view, not its backing buffer: only `back[2..4]` may
  // be written.
  const back = new Uint8Array([1, 2, 3, 4]);
  const res = encoder.encodeInto("ab", back.subarray(2));
  if (res.read !== 2 || res.written !== 2) {
    cmd.echo(`failed-count, read:${res.read}, written:${res.written}`);
  }
  if (back[0] !== 1 || back[1] !== 2 || back[2] !== 0x61 || back[3] !== 0x62) {
    cmd.echo(`failed-bytes, back:${Array.from(back)}`);
  }

  // A view shorter than the source stops at the view's end.
  const back2 = new Uint8Array([0, 0, 0, 0, 0, 0]);
  const res2 = encoder.encodeInto("abc", back2.subarray(1, 3));
  if (res2.written !== 2) {
    cmd.echo(`failed-short, written:${res2.written}`);
  }
  if (
    back2[0] !== 0 ||
    back2[1] !== 0x61 ||
    back2[2] !== 0x62 ||
    back2[3] !== 0
  ) {
    cmd.echo(`failed-short-bytes, back2:${Array.from(back2)}`);
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_encode_into_char_boundary() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const encoder = new TextEncoder();

  // "±" is 2 UTF-8 bytes but 1 UTF-16 code unit.
  const two = new Uint8Array(2);
  const r1 = encoder.encodeInto("±", two);
  if (r1.read !== 1 || r1.written !== 2) {
    cmd.echo(`failed-two, read:${r1.read}, written:${r1.written}`);
  }
  if (two[0] !== 0xc2 || two[1] !== 0xb1) {
    cmd.echo(`failed-two-bytes, two:${Array.from(two)}`);
  }

  // One byte is not enough: nothing is read, nothing is written.
  const one = new Uint8Array([0xff]);
  const r2 = encoder.encodeInto("±", one);
  if (r2.read !== 0 || r2.written !== 0) {
    cmd.echo(`failed-one, read:${r2.read}, written:${r2.written}`);
  }
  if (one[0] !== 0xff) {
    cmd.echo(`failed-one-bytes, one:${Array.from(one)}`);
  }

  // "𝓽" is 4 UTF-8 bytes but 2 UTF-16 code units.
  const three = new Uint8Array(3);
  const r3 = encoder.encodeInto("𝓽", three);
  if (r3.read !== 0 || r3.written !== 0) {
    cmd.echo(`failed-three, read:${r3.read}, written:${r3.written}`);
  }
  const four = new Uint8Array(4);
  const r4 = encoder.encodeInto("𝓽", four);
  if (r4.read !== 2 || r4.written !== 4) {
    cmd.echo(`failed-four, read:${r4.read}, written:${r4.written}`);
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_encode_lone_surrogate() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const encoder = new TextEncoder();

  // U+FFFD is EF BF BD: a lone surrogate cannot be encoded, so it is replaced
  // instead of throwing.
  const high = Array.from(encoder.encode("\uD800")).join(",");
  if (high !== "239,191,189") {
    cmd.echo(`failed-high, bytes:${high}`);
  }
  const low = Array.from(encoder.encode("a\uDC00b")).join(",");
  if (low !== "97,239,191,189,98") {
    cmd.echo(`failed-low, bytes:${low}`);
  }

  // A valid pair is not a lone surrogate and must survive as one code point.
  const pair = Array.from(encoder.encode("\uD800\uDC00")).join(",");
  if (pair !== "240,144,128,128") {
    cmd.echo(`failed-pair, bytes:${pair}`);
  }

  const dest = new Uint8Array(3);
  const res = encoder.encodeInto("\uD800", dest);
  if (res.read !== 1 || res.written !== 3) {
    cmd.echo(`failed-into, read:${res.read}, written:${res.written}`);
  }
  if (Array.from(dest).join(",") !== "239,191,189") {
    cmd.echo(`failed-into-bytes, dest:${Array.from(dest)}`);
  }

  // The replacement needs 3 bytes: it does not fit, so nothing is written.
  const small = new Uint8Array(2);
  const res2 = encoder.encodeInto("\uD800", small);
  if (res2.read !== 0 || res2.written !== 0) {
    cmd.echo(`failed-small, read:${res2.read}, written:${res2.written}`);
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_decode1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const s1 = "This is some data";
  const s2 = "你好，世界！";
  const encoder = new TextEncoder();
  const bytes1 = encoder.encode(s1);
  const bytes2 = encoder.encode(s2);

  const decoder3 = new TextDecoder();
  const s3 = decoder3.decode(bytes1);
  const decoder4 = new TextDecoder();
  const s4 = decoder4.decode(bytes2);
  const s5 = decoder4.decode(bytes2);

  if (s1 !== s3) {
    cmd.echo("failed-1");
  }
  if (s2 !== s4) {
    cmd.echo("failed-2");
  }
  if (s2 !== s5) {
    cmd.echo("failed-3");
  }

  cmd.echo(decoder3.encoding);
  cmd.echo(decoder3.fatal);
  cmd.echo(decoder3.ignoreBOM);
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 3);
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "utf-8");
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "false");
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "false");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_decode2() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const s1 = "This is some data";
  const s2 = "你好，世界！";
  const encoder = new TextEncoder();
  const bytes1 = encoder.encode(s1);
  const bytes2 = encoder.encode(s2);

  const decoder3 = new TextDecoder("utf-8", {fatal: true, ignoreBOM: false});
  const s3 = decoder3.decode(bytes1);
  const decoder4 = new TextDecoder("utf-8", {fatal:false, ignoreBOM: true});
  const s4 = decoder4.decode(bytes2);
  const s5 = decoder4.decode(bytes2);

  if (s1 !== s3) {
    cmd.echo("failed-1");
  }
  if (s2 !== s4) {
    cmd.echo("failed-2");
  }
  if (s2 !== s5) {
    cmd.echo("failed-3");
  }

  cmd.echo(decoder3.encoding);
  cmd.echo(decoder3.fatal);
  cmd.echo(decoder3.ignoreBOM);
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 3);
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "utf-8");
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "true");
    let actual = contents.message_history_mut().pop().unwrap();
    assert_eq!(actual, "false");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_decode3() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const fixture = new Uint8Array([
    0xf0, 0x9d, 0x93, 0xbd,
    0xf0, 0x9d, 0x93, 0xae,
    0xf0, 0x9d, 0x94, 0x81,
    0xf0, 0x9d, 0x93, 0xbd
  ]);
  const decoder = new TextDecoder();
  if (decoder.decode(fixture) !== "𝓽𝓮𝔁𝓽") {
    cmd.echo("failed");
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_decode4() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const fixture1 = new Uint8Array([
    0xf0, 0x9d,
  ]);
  const fixture2 = new Uint8Array([
    0x93, 0xbd,
    0xf0, 0x9d, 0x93, 0xae,
    0xf0, 0x9d, 0x94, 0x81,
    0xf0, 0x9d, 0x93, 0xbd
  ]);

  const decoder = new TextDecoder();
  let s = "";
  s += decoder.decode(fixture1, {stream:true});
  s += decoder.decode(fixture2, {stream:true});
  s += decoder.decode(undefined, {stream:false});

  if (s !== "𝓽𝓮𝔁𝓽") {
    cmd.echo("failed");
  }
  if (decoder.decode(new Uint8Array([0x41])) !== "A") {
    cmd.echo("failed-reuse-after-flush");
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[test]
#[cfg_attr(miri, ignore)]
fn test_abandoned_stream_decoder_is_collected() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    ctx.eval::<(), _>(
      r#"
      const internal = __InternalRsvimGlobalObject;
      const createStreamDecoder = internal.global_encoding_create_stream_decoder;
      let nativeDecoder;
      internal.global_encoding_create_stream_decoder = (...args) => {
        const handle = createStreamDecoder(...args);
        nativeDecoder = new WeakRef(handle);
        return handle;
      };

      let decoder = new TextDecoder();
      decoder.self = decoder;
      decoder.decode(new Uint8Array([0xe4]), { stream: true });
      "#,
    )
    .catch(&ctx)
    .unwrap();

    ctx.run_gc();
    assert!(ctx.eval::<bool, _>("nativeDecoder.deref() !== undefined").unwrap());

    ctx.eval::<(), _>("decoder = null").unwrap();
    ctx.run_gc();
    assert!(ctx.eval::<bool, _>("nativeDecoder.deref() === undefined").unwrap());
  });
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_decode5() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";
  const fixture = new Uint8Array([0x89, 0x95, 0x9f, 0xbf]);
  const decoder = new TextDecoder("ascii");
  if (decoder.decode(fixture) !== "‰•Ÿ¿") {
    cmd.echo("failed");
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_decode_view() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";

  // Only the bytes the view covers are decoded, not the whole buffer.
  const utf8 = new Uint8Array([0x41, 0xe4, 0xbd, 0xa0, 0x42]);
  if (new TextDecoder().decode(utf8.subarray(1, 4)) !== "你") {
    cmd.echo("failed-subarray");
  }

  const buf = new Uint8Array([0xff, 0xff, 0x41, 0x42, 0x43]);
  if (new TextDecoder().decode(new DataView(buf.buffer, 2, 2)) !== "AB") {
    cmd.echo("failed-dataview");
  }

  const utf16 = new Uint8Array([0x00, 0x00, 0x41, 0x00, 0x42, 0x00]);
  if (new TextDecoder("utf-16le").decode(utf16.subarray(2, 4)) !== "A") {
    cmd.echo("failed-utf16le");
  }

  // The streaming decoder takes a view as well.
  const decoder = new TextDecoder();
  let s = "";
  s += decoder.decode(utf8.subarray(0, 1), { stream: true });
  s += decoder.decode(utf8.subarray(1, 4), { stream: true });
  s += decoder.decode(utf8.subarray(4, 5), { stream: false });
  if (s !== "A你B") {
    cmd.echo(`failed-stream, s:${s}`);
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let actual = contents.message_history().is_empty();
    assert!(actual);
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_decoder_encoding_name() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  import cmd from "rsvim:cmd";

  // The encoding getter reports the canonical name, not the caller's label.
  const cases = [
    ["  UTF-8 ", "utf-8"],
    ["gb2312", "gbk"],
    ["utf-16", "utf-16le"],
    ["sjis", "shift_jis"],
    ["  UTF-16LE  ", "utf-16le"],
    ["latin1", "windows-1252"],
  ];
  for (const [label, expected] of cases) {
    const actual = new TextDecoder(label).encoding;
    if (actual !== expected) {
      cmd.echo(`failed-label, label:${label}, actual:${actual}, expected:${expected}`);
    }
  }
  const byDefault = new TextDecoder().encoding;
  if (byDefault !== "utf-8") {
    cmd.echo(`failed-default, actual:${byDefault}`);
  }

  // The canonical name is a label as well, so decoding still works.
  const gbk = new TextDecoder("gb2312");
  if (gbk.decode(new Uint8Array([0xc4, 0xe3])) !== "你") {
    cmd.echo(`failed-gbk-decode, s:${gbk.decode(new Uint8Array([0xc4, 0xe3]))}`);
  }

  // Unknown labels and all labels for the replacement encoding throw RangeError.
  const unsupportedLabels = [
    "FooEncoding",
    "replacement",
    "csiso2022kr",
    "hz-gb-2312",
    "iso-2022-cn",
    "iso-2022-cn-ext",
    "iso-2022-kr",
    "  ISO-2022-KR  ",
  ];
  for (const label of unsupportedLabels) {
    let rangeError = false;
    try {
      new TextDecoder(label);
    } catch (err) {
      rangeError = err instanceof RangeError;
    }
    if (!rangeError) {
      cmd.echo(`expected RangeError for ${JSON.stringify(label)}`);
    }
  }
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let contents = lock!(event_loop.editor.cmdline_text);
    let messages = contents.message_history();
    assert!(messages.is_empty(), "{messages:?}");
  }

  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn test_decode_failed1() -> IoResult<()> {
  test_log_init();

  let terminal_cols = 10_u16;
  let terminal_rows = 10_u16;

  let mocked_events = vec![MockEvent::SleepFor(Duration::from_millis(50))];
  let src: &str = r#"
  const decoder = new TextDecoder("FooEncoding");
"#;

  // Prepare $RSVIM_CONFIG/rsvim.js
  let _tp = make_configs(vec![(Path::new("rsvim.js"), src)]);

  let mut event_loop =
    make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

  event_loop.init()?;
  event_loop
    .run_mock_events(MockEventReader::new(mocked_events))
    .await?;
  event_loop.shutdown()?;

  // After
  {
    let mut contents = lock!(event_loop.editor.cmdline_text);
    let n = contents.message_history().len();
    assert_eq!(n, 1);
    let actual = contents.message_history_mut().pop().unwrap();
    info!("actual:{:?}", actual);
    assert!(actual.contains("unknown encoding FooEncoding"));
  }

  Ok(())
}

#[test]
#[cfg_attr(miri, ignore)]
fn test_shared_array_buffer() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    ctx
      .eval::<(), _>(
        r#"
        function check(actual, expected, message) {
          const a = JSON.stringify(actual);
          const e = JSON.stringify(expected);
          if (a !== e) throw new Error(`${message}: got ${a}, expected ${e}`);
        }

        const sab = new SharedArrayBuffer(5);
        new Uint8Array(sab).set([0x41, 0xe4, 0xbd, 0xa0, 0x42]);

        check(new TextDecoder().decode(sab), "A你B", "decode a SharedArrayBuffer");
        check(new TextDecoder().decode(new Uint8Array(sab, 1, 3)), "你",
          "decode a Uint8Array over a SharedArrayBuffer");
        check(new TextDecoder().decode(new DataView(sab, 1, 3)), "你",
          "decode a DataView over a SharedArrayBuffer");

        const decoder = new TextDecoder();
        const head = decoder.decode(sab.slice(0, 2), { stream: true });
        check(head + decoder.decode(sab.slice(2)), "A你B",
          "stream SharedArrayBuffer chunks");

        const dest = new SharedArrayBuffer(4);
        check(new TextEncoder().encodeInto("ab", new Uint8Array(dest, 1)),
          { read: 2, written: 2 }, "encodeInto a SharedArrayBuffer view");
        check(Array.from(new Uint8Array(dest)), [0, 0x61, 0x62, 0],
          "encodeInto writes inside the view");
        "#,
      )
      .catch(&ctx)
      .unwrap();
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn test_fatal_decode_error() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    ctx
      .eval::<(), _>(
        r#"
        function checkError(name, action, encoding) {
          try {
            action();
          } catch (error) {
            const message = `The encoded data was not valid for encoding ${encoding}`;
            if (error instanceof TypeError &&
                error.code === "ERR_ENCODING_INVALID_ENCODED_DATA" &&
                error.message === message) {
              return;
            }
            throw new Error(`${name}: got ${error} with code ${error.code}`);
          }
          throw new Error(`${name}: expected an error`);
        }

        const utf8 = new TextDecoder("utf-8", { fatal: true });
        checkError("single", () => utf8.decode(Uint8Array.of(0xff)), "utf-8");
        checkError("stream", () => utf8.decode(Uint8Array.of(0x41, 0xff), { stream: true }),
          "utf-8");
        checkError("stream flush", () => {
          utf8.decode(Uint8Array.of(0xe4), { stream: true });
          utf8.decode();
        }, "utf-8");

        // The message names the canonical encoding, not the caller's label.
        const sjis = new TextDecoder("SJIS", { fatal: true });
        checkError("shift_jis", () => sjis.decode(Uint8Array.of(0x82)), "shift_jis");

        if (utf8.decode(Uint8Array.of(0x41)) !== "A") {
          throw new Error("decoder should stay usable after a fatal error");
        }
        "#,
      )
      .catch(&ctx)
      .unwrap();
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn test_to_string_tag() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    ctx
      .eval::<(), _>(
        r#"
        function check(actual, expected, message) {
          const a = JSON.stringify(actual);
          const e = JSON.stringify(expected);
          if (a !== e) throw new Error(`${message}: got ${a}, expected ${e}`);
        }

        for (const [Class, name] of [[TextEncoder, "TextEncoder"], [TextDecoder, "TextDecoder"]]) {
          check(Object.prototype.toString.call(new Class()), `[object ${name}]`,
            `${name} instance tag`);
          check(String(new Class()), `[object ${name}]`, `${name} string conversion`);

          const descriptor = Object.getOwnPropertyDescriptor(Class.prototype, Symbol.toStringTag);
          check(descriptor,
            { value: name, writable: false, enumerable: false, configurable: true },
            `${name} toStringTag descriptor`);
        }
        "#,
      )
      .catch(&ctx)
      .unwrap();
  });
}

#[test]
#[cfg_attr(miri, ignore)]
fn test_decode_worst_case_output() {
  test_log_init();
  let mut js = make_js_runtime();
  js.enter(|ctx| {
    ctx
      .eval::<(), _>(
        r#"
        function check(actual, expected, message) {
          if (actual !== expected) {
            throw new Error(`${message}: got ${JSON.stringify(actual)}`);
          }
        }

        // Every malformed byte becomes U+FFFD, three UTF-8 bytes per input byte.
        check(new TextDecoder().decode(new Uint8Array(1000).fill(0xff)),
          "�".repeat(1000), "malformed utf-8");

        // A single-byte legacy encoding: 0x80 is the euro sign, three UTF-8 bytes.
        check(new TextDecoder("windows-1252").decode(new Uint8Array(1000).fill(0x80)),
          "€".repeat(1000), "windows-1252");

        // A truncated sequence pending from the previous chunk is flushed as U+FFFD
        // together with the new chunk's malformed bytes.
        const decoder = new TextDecoder();
        check(decoder.decode(Uint8Array.of(0xf0, 0x9f), { stream: true }), "", "pending");
        check(decoder.decode(Uint8Array.of(0xff, 0xff)), "�".repeat(3), "flush");

        // Lone UTF-16 surrogates decode to U+FFFD; split BOM across chunks.
        check(new TextDecoder("utf-16le").decode(Uint8Array.of(0x00, 0xd8, 0x00, 0xdc, 0x00, 0xdc)),
          "\u{10000}�", "utf-16le surrogates");
        const utf16 = new TextDecoder("utf-16be");
        check(utf16.decode(Uint8Array.of(0xfe), { stream: true }), "", "half BOM");
        check(utf16.decode(Uint8Array.of(0xff, 0x00, 0x41)), "A", "rest of BOM");

        // The fatal path sizes its buffer without room for replacements.
        check(new TextDecoder("gb18030", { fatal: true })
          .decode(Uint8Array.of(0x81, 0x30, 0x81, 0x30, 0xa1, 0xa1)),
          "\u0080　", "fatal gb18030");
        "#,
      )
      .catch(&ctx)
      .unwrap();
  });
}
