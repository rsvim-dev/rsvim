use super::core_loader::*;
use crate::cli::CliOptions;
use crate::prelude::*;
use crate::tests::evloop::*;
use crate::tests::log::init as test_log_init;
use rquickjs::Context;
use rquickjs::Error as JsError;
use rquickjs::Runtime;
use rquickjs::loader::Loader;
use rquickjs::loader::Resolver;

#[test]
#[cfg_attr(miri, ignore)]
fn unknown_specifier_falls_through1() {
  test_log_init();
  let rt = Runtime::new().unwrap();
  let ctx = Context::full(&rt).unwrap();
  ctx.with(|ctx| {
    // Only `Resolving`/`Loading` errors let the tuple impl try the next
    // resolver/loader, anything else would abort the chain.
    for name in ["rsvim:nope", "node:fs", "fs", "./buf.js", "rsvim:"] {
      let resolved = CoreResolver.resolve(&ctx, "file:///a.js", name, None);
      assert!(
        matches!(resolved, Err(JsError::Resolving { .. })),
        "{name}: {resolved:?}"
      );
      let loaded = CoreLoader.load(&ctx, name, None);
      assert!(
        matches!(loaded, Err(JsError::Loading { .. })),
        "{name}: {:?}",
        loaded.err()
      );
    }
    for name in CORE_MODULES {
      let specifier = format!("rsvim:{name}");
      let resolved =
        CoreResolver.resolve(&ctx, "file:///a.js", &specifier, None);
      assert_eq!(resolved.unwrap(), specifier);
    }
  });
}

async fn config_messages(root: &Path) -> IoResult<Vec<String>> {
  let mut event_loop = make_event_loop(10, 10, CliOptions::empty(), root);
  event_loop.init()?;
  event_loop
    ._run_mock_operations(MockOperationReader::new(vec![
      MockOperation::WaitIdle,
    ]))
    .await?;
  event_loop.shutdown()?;
  let mut contents = lock!(event_loop.editor.cmdline_text);
  Ok(contents.message_history_mut().drain(..).collect())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn import_core_modules1() -> IoResult<()> {
  test_log_init();

  // Static and dynamic imports give the same object as the `Rsvim` global, in
  // the entry and in a module imported by it.
  let entry = r#"
import buf from "rsvim:buf";
import cmd from "rsvim:cmd";
import fs from "rsvim:fs";
import opt from "rsvim:opt";
import process from "rsvim:process";
import syn from "rsvim:syn";
import { same } from "./util.js";
const modules = { buf, cmd, fs, opt, process, syn };
for (const [name, value] of Object.entries(modules)) {
  const dynamic = (await import(`rsvim:${name}`)).default;
  cmd.echo(`${name} ${value === Rsvim[name] && dynamic === value}`);
}
cmd.echo(`util ${same}`);
"#;
  let util = r#"
import fs from "rsvim:fs";
export const same = fs === Rsvim.fs;
"#;
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), entry),
    (Path::new("util.js"), util),
  ]);

  let messages = config_messages(_tp.path()).await?;
  info!("messages:{messages:?}");
  assert_eq!(
    messages,
    vec![
      "buf true",
      "cmd true",
      "fs true",
      "opt true",
      "process true",
      "syn true",
      "util true",
    ]
  );
  Ok(())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn import_core_modules_failed1() -> IoResult<()> {
  test_log_init();

  let entry = r#"
const cases = [
  ["rsvim:nope", undefined],
  ["node:fs", undefined],
  ["node:process", undefined],
  ["rsvim:fs", { with: { type: "json" } }],
];
for (const [spec, opts] of cases) {
  try {
    await import(spec, opts);
    Rsvim.cmd.echo(`ok ${spec}`);
  } catch (e) {
    Rsvim.cmd.echo(`err ${spec} ${e.message}`);
  }
}
"#;
  let _tp = make_configs(vec![(Path::new("rsvim.js"), entry)]);

  let messages = config_messages(_tp.path()).await?;
  info!("messages:{messages:?}");
  assert_eq!(messages.len(), 4, "{messages:?}");
  for (message, spec) in
    messages
      .iter()
      .zip(["rsvim:nope", "node:fs", "node:process", "rsvim:fs"])
  {
    assert!(
      message.starts_with(&format!("err {spec} Error resolving module")),
      "{messages:?}"
    );
  }
  assert!(
    messages[3]
      .contains(r#"does not support the import attribute `type: "json"`"#),
    "{messages:?}"
  );
  Ok(())
}
