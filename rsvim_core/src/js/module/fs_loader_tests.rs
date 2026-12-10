use super::fs_loader::*;
use crate::cli::CliOptions;
use crate::prelude::*;
use crate::tests::evloop::*;
use crate::tests::log::init as test_log_init;
use rquickjs::Context;
use rquickjs::Result as JsResult;
use rquickjs::Runtime;
use rquickjs::loader::Resolver;
use url::Url;

/// Resolves `specifier` from the `base` directory through the engine's
/// resolver, and returns the resolved file path.
fn resolve(
  resolver: &FsResolver,
  base: &str,
  specifier: &str,
) -> JsResult<String> {
  let base = Url::from_directory_path(base).expect("absolute base directory");
  let runtime = Runtime::new()?;
  let context = Context::base(&runtime)?;
  let url = context.with(|ctx| {
    Resolver::resolve(
      &mut resolver.clone(),
      &ctx,
      base.as_str(),
      specifier,
      None,
    )
  })?;
  let path = Url::parse(&url)
    .expect("resolved module URL")
    .to_file_path()
    .expect("resolved file URL");
  Ok(path.to_string_lossy().into_owned())
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn file_path1() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - 005_more_imports.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("005_more_imports.js"), src),
  ]);

  let base: Option<&str> = None;
  let specifier = make_path_config(&_tp)
    .config_home()
    .join("005_more_imports.js");
  let specifier = specifier.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(
    &resolver,
    &make_path_config(&_tp).config_home().to_string_lossy(),
    &specifier,
  );
  info!(
    "base:{:?},specifier:{:?},actual:{:?}",
    base, specifier, actual,
  );
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&specifier).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn file_path2() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/tests/006_more_imports.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/tests/006_more_imports.js"), src),
  ]);

  let base = make_path_config(&_tp)
    .config_home()
    .join("core")
    .join("tests");
  let base = base.to_string_lossy().to_string();
  let specifier = "./006_more_imports.js";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("core")
    .join("tests")
    .join("006_more_imports.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn file_path3() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/006_more_imports.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/006_more_imports.js"), src),
  ]);

  let base = make_path_config(&_tp).config_home().join("core/tests/");
  let base = base.to_string_lossy().to_string();
  let specifier = "../006_more_imports.js";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("core/006_more_imports.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn file_path4() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/tests/006_more_imports.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/tests/006_more_imports.js"), src),
  ]);

  let base = make_path_config(&_tp)
    .config_home()
    .to_string_lossy()
    .to_string();
  let specifier = make_path_config(&_tp)
    .config_home()
    .join("core/tests/006_more_imports.js");
  let specifier = specifier.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, &specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{:?},specifier:{:?},actual:{:?}",
    base, specifier, actual,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&specifier).normalize().unwrap()
  );
}

#[test]
fn file_path_failed4() {
  test_log_init();

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/tests/006_more_imports.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/tests/006_more_imports.js"), ""),
  ]);

  let base = make_path_config(&_tp).config_home().join("../core/tests/");
  let base = base.to_string_lossy().to_string();
  let specifier = make_path_config(&_tp)
    .config_home()
    .join("../core/tests/006_more_imports.js");
  let specifier = specifier.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, &specifier);
  assert!(actual.is_err());
  info!("resolve error: {:?}", actual);
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn file_path5() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - 006_more_imports.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("006_more_imports.js"), src),
  ]);

  let specifier = "./006_more_imports.js";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("006_more_imports.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(
    &resolver,
    &make_path_config(&_tp).config_home().to_string_lossy(),
    specifier,
  );
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:None,specifier:{:?},actual:{:?},expect:{:?}",
    specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[test]
#[cfg_attr(miri, ignore)]
fn file_path6() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - 006_more_imports.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("006_more_imports.js"), src),
  ]);

  let specifier = "006_more_imports.js";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("006_more_imports.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(
    &resolver,
    &make_path_config(&_tp).config_home().to_string_lossy(),
    specifier,
  );
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    make_path_config(&_tp).config_home(),
    specifier,
    actual,
    expect
  );
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  assert!(
    Path::new(&actual)
      .normalize()
      .unwrap()
      .as_path()
      .to_string_lossy()
      .contains(&expect)
      || Path::new(&expect)
        .normalize()
        .unwrap()
        .as_path()
        .to_string_lossy()
        .contains(&actual)
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn folder_path1() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/tests/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/tests/006_more_imports/index.js"), src),
  ]);

  let base = make_path_config(&_tp).config_home().join("core/tests/");
  let base = base.to_string_lossy().to_string();
  let specifier = "./006_more_imports";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("core/tests/006_more_imports/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{base:?},specifier:{:?},actual:{:?},expect:{:?}",
    specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn folder_path2() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/006_more_imports/index.js"), src),
  ]);

  let base = make_path_config(&_tp).config_home().join("core/tests");
  let base = base.to_string_lossy().to_string();
  let specifier = "../006_more_imports/";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("core/006_more_imports/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn folder_path3() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/006_more_imports/index.js"), src),
  ]);

  let specifier = make_path_config(&_tp)
    .config_home()
    .join("core/006_more_imports/");
  let specifier = specifier.to_string_lossy().to_string();
  let expect = make_path_config(&_tp)
    .config_home()
    .join("core/006_more_imports/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(
    &resolver,
    &make_path_config(&_tp).config_home().to_string_lossy(),
    &specifier,
  );
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "specifier:{:?},actual:{:?},expect:{:?}",
    specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn folder_path4() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/tests/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/tests/006_more_imports/index.js"), src),
  ]);

  let base = make_path_config(&_tp).config_home().join("core/tests");
  let base = base.to_string_lossy().to_string();
  let specifier = make_path_config(&_tp)
    .config_home()
    .join("core/tests/006_more_imports/");
  let specifier = specifier.to_string_lossy().to_string();
  let expect = make_path_config(&_tp)
    .config_home()
    .join("core/tests/006_more_imports/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, &specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[test]
fn folder_path_failed5() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/006_more_imports/index.js"), src),
  ]);

  let base = make_path_config(&_tp).config_home().join("core/tests");
  let base = base.to_string_lossy().to_string();
  let specifier = "./006_more_imports";

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  assert!(actual.is_err());
}

#[test]
fn folder_path_failed6() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/006_more_imports/index.js"), src),
  ]);

  let base = make_path_config(&_tp).config_home().join("core/tests");
  let base = base.to_string_lossy().to_string();
  let specifier = make_path_config(&_tp)
    .config_home()
    .join("core/tests/006_more_imports");
  let specifier = specifier.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, &specifier);
  assert!(actual.is_err());
}

#[test]
#[cfg_attr(miri, ignore)]
fn folder_path_failed7() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/006_more_imports/lib.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/006_more_imports/lib.js"), src),
  ]);

  let specifier = make_path_config(&_tp)
    .config_home()
    .join("core/006_more_imports/");
  let specifier = specifier.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(
    &resolver,
    &make_path_config(&_tp).config_home().to_string_lossy(),
    &specifier,
  );
  assert!(actual.is_err());
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package1() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  let pkg_src: &str = r#"
{
  "main": "./lib/index.js"
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - core/tests/006_more_imports/lib/index.js
  // - core/tests/006_more_imports/package.json
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("core/tests/006_more_imports/lib/index.js"), src),
    (
      Path::new("core/tests/006_more_imports/package.json"),
      pkg_src,
    ),
  ]);

  let base = make_path_config(&_tp).config_home().join("core/tests/");
  let base = base.to_string_lossy().to_string();
  let specifier = "./006_more_imports";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("core/tests/006_more_imports/lib/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package_failed2_1() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - node_modules/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("node_modules/006_more_imports/index.js"), src),
  ]);

  let base = make_path_config(&_tp)
    .config_home()
    .to_string_lossy()
    .to_string();
  let specifier = "./006_more_imports";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("node_modules/006_more_imports/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect
  );
  assert!(actual.is_err());
  // let actual = actual.unwrap();
  // assert_eq!(
  //   Path::new(&actual).normalize().unwrap(),
  //   Path::new(&expect).normalize().unwrap()
  // );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package_failed2_2() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - node_modules/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("node_modules/006_more_imports/index.js"), src),
  ]);

  let base = make_path_config(&_tp)
    .config_home()
    .to_string_lossy()
    .to_string();
  let specifier = "./006_more_imports/";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("node_modules/006_more_imports/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect
  );
  assert!(actual.is_err());
  // let actual = actual.unwrap();
  // assert_eq!(
  //   Path::new(&actual).normalize().unwrap(),
  //   Path::new(&expect).normalize().unwrap()
  // );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package3() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - node_modules/006_more_imports/index.js
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("node_modules/006_more_imports/index.js"), src),
  ]);

  let specifier = "006_more_imports";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("node_modules/006_more_imports/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(
    &resolver,
    &make_path_config(&_tp).config_home().to_string_lossy(),
    specifier,
  );
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "specifier:{:?},actual:{:?},expect:{:?}",
    specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package4() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  let pkg: &str = r#"
{
  "exports": "./index.js"
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - node_modules/006_more_imports/index.js
  // - node_modules/006_more_imports/package.json
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("node_modules/006_more_imports/index.js"), src),
    (Path::new("node_modules/006_more_imports/package.json"), pkg),
  ]);

  let specifier = "006_more_imports";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("node_modules/006_more_imports/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(
    &resolver,
    &make_path_config(&_tp).config_home().to_string_lossy(),
    specifier,
  );
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "specifier:{:?},actual:{:?},expect:{:?}",
    specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package5() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  let pkg: &str = r#"
{
  "exports": "./dist/index.js"
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - node_modules/006_more_imports/dist/index.js
  // - node_modules/006_more_imports/package.json
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (
      Path::new("node_modules/006_more_imports/dist/index.js"),
      src,
    ),
    (Path::new("node_modules/006_more_imports/package.json"), pkg),
  ]);

  let base = make_path_config(&_tp)
    .config_home()
    .to_string_lossy()
    .to_string();
  let specifier = "006_more_imports";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("node_modules/006_more_imports/dist/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package6() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  let pkg: &str = r#"
{
  "exports": "./dist/index.js"
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - node_modules/006_more_imports/dist/index.js
  // - node_modules/006_more_imports/package.json
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (
      Path::new("node_modules/006_more_imports/dist/index.js"),
      src,
    ),
    (Path::new("node_modules/006_more_imports/package.json"), pkg),
  ]);

  let base = make_path_config(&_tp).config_home().join("node_modules");
  let base = base.to_string_lossy().to_string();
  let specifier = "006_more_imports";
  let expect = make_path_config(&_tp)
    .config_home()
    .join("node_modules/006_more_imports/dist/index.js");
  let expect = expect.to_string_lossy().to_string();

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(&resolver, &base, specifier);
  assert!(actual.is_ok());
  let actual = actual.unwrap();
  info!(
    "base:{:?},specifier:{:?},actual:{:?},expect:{:?}",
    base, specifier, actual, expect,
  );
  assert_eq!(
    Path::new(&actual).normalize().unwrap(),
    Path::new(&expect).normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package_failed7() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  let pkg: &str = r#"
{
  "exports": "./dist/index.js"
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - node_modules/006_more_imports/index.js
  // - node_modules/006_more_imports/package.json
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("node_modules/006_more_imports/index.js"), src),
    (Path::new("node_modules/006_more_imports/package.json"), pkg),
  ]);

  let specifier = "006_more_imports";

  // Run tests.
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let actual = resolve(
    &resolver,
    &make_path_config(&_tp).config_home().to_string_lossy(),
    specifier,
  );
  assert!(actual.is_err());
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package_exports_conditions1() {
  test_log_init();

  let cases: Vec<(&str, &str)> = vec![
    // Only `import` condition.
    (r#"{"exports": {"import": "./esm.js"}}"#, "esm.js"),
    // Dual package, `import` before `require`/`default`.
    (
      r#"{"exports": {"import": "./esm.js", "require": "./cjs.js", "default": "./cjs.js"}}"#,
      "esm.js",
    ),
    // Nested under subpath ".".
    (
      r#"{"exports": {".": {"import": "./esm.js", "default": "./d.js"}}}"#,
      "esm.js",
    ),
  ];

  for (pkg, expect_file) in cases {
    let _tp = make_configs(vec![
      (Path::new("rsvim.js"), ""),
      (Path::new("node_modules/dual/package.json"), pkg),
      (Path::new("node_modules/dual/esm.js"), "export default 1;"),
      (Path::new("node_modules/dual/cjs.js"), "module.exports = 1;"),
      (Path::new("node_modules/dual/d.js"), "export default 2;"),
    ]);

    let config_home = make_path_config(&_tp).config_home().clone();
    let resolver = FsResolver::new(&make_path_config(&_tp));
    let actual = resolve(&resolver, &config_home.to_string_lossy(), "dual");
    assert!(actual.is_ok(), "pkg:{pkg}, actual:{actual:?}");
    let expect = config_home.join("node_modules/dual").join(expect_file);
    assert_eq!(
      Path::new(&actual.unwrap()).normalize().unwrap(),
      expect.normalize().unwrap(),
      "pkg:{pkg}"
    );
  }
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package_imports_conditions1() {
  test_log_init();

  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (
      Path::new("node_modules/host/package.json"),
      r##"{"imports": {"#alias": {"import": "./esm.js", "default": "./cjs.js"}}}"##,
    ),
    (Path::new("node_modules/host/index.js"), ""),
    (Path::new("node_modules/host/esm.js"), "export default 1;"),
    (Path::new("node_modules/host/cjs.js"), "module.exports = 1;"),
  ]);

  let config_home = make_path_config(&_tp).config_home().clone();
  let base = config_home.join("node_modules/host");
  let resolver = FsResolver::new(&make_path_config(&_tp));
  let actual = resolve(&resolver, &base.to_string_lossy(), "#alias");
  assert!(actual.is_ok(), "actual:{actual:?}");
  assert_eq!(
    Path::new(&actual.unwrap()).normalize().unwrap(),
    base.join("esm.js").normalize().unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn npm_package_nested_dependency1() {
  test_log_init();

  // `node_modules/host/node_modules/dep` (v1) shadows `node_modules/dep` (v2)
  // for imports coming from inside `host`.
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("node_modules/host/index.js"), ""),
    (
      Path::new("node_modules/host/node_modules/dep/index.js"),
      "// v1",
    ),
    (Path::new("node_modules/dep/index.js"), "// v2"),
  ]);

  let config_home = make_path_config(&_tp).config_home().clone();
  let resolver = FsResolver::new(&make_path_config(&_tp));

  let from_host = config_home.join("node_modules/host");
  let actual = resolve(&resolver, &from_host.to_string_lossy(), "dep");
  assert!(actual.is_ok(), "actual:{actual:?}");
  assert_eq!(
    Path::new(&actual.unwrap()).normalize().unwrap(),
    config_home
      .join("node_modules/host/node_modules/dep/index.js")
      .normalize()
      .unwrap()
  );

  // From config home, falls back to top level `node_modules`.
  let actual = resolve(&resolver, &config_home.to_string_lossy(), "dep");
  assert!(actual.is_ok(), "actual:{actual:?}");
  assert_eq!(
    Path::new(&actual.unwrap()).normalize().unwrap(),
    config_home
      .join("node_modules/dep/index.js")
      .normalize()
      .unwrap()
  );
}

#[tokio::test]
#[cfg_attr(miri, ignore)]
async fn node_builtin_module1() {
  test_log_init();

  let src: &str = r#"
export function sayHello() {
    console.log('Hello, World!');
}
"#;

  let pkg: &str = r#"
{
  "main": "./index.js"
}
"#;

  // Prepare $RSVIM_CONFIG:
  // - rsvim.js
  // - node_modules/{os,fs,net,path}/index.js
  // - node_modules/{os,fs,net,path}/package.json
  let _tp = make_configs(vec![
    (Path::new("rsvim.js"), ""),
    (Path::new("node_modules/os/index.js"), src),
    (Path::new("node_modules/os/package.json"), pkg),
    (Path::new("node_modules/fs/index.js"), src),
    (Path::new("node_modules/fs/package.json"), pkg),
    (Path::new("node_modules/net/index.js"), src),
    (Path::new("node_modules/net/package.json"), pkg),
    (Path::new("node_modules/path/index.js"), src),
    (Path::new("node_modules/path/package.json"), pkg),
  ]);

  // os
  {
    let specifier = "os";
    let expect = make_path_config(&_tp)
      .config_home()
      .join("node_modules/os/index.js");
    let expect = expect.to_string_lossy().to_string();

    // Run tests.
    let resolver = FsResolver::new(&make_path_config(&_tp));

    let actual = resolve(
      &resolver,
      &make_path_config(&_tp).config_home().to_string_lossy(),
      specifier,
    );
    assert!(actual.is_ok());
    let actual = actual.unwrap();
    info!(
      "specifier:{:?},actual:{:?},expect:{:?}",
      specifier, actual, expect,
    );
    assert_eq!(
      Path::new(&actual).normalize().unwrap(),
      Path::new(&expect).normalize().unwrap()
    );
  }

  // fs
  {
    let specifier = "fs";
    let expect = make_path_config(&_tp)
      .config_home()
      .join("node_modules/fs/index.js");
    let expect = expect.to_string_lossy().to_string();

    // Run tests.
    let resolver = FsResolver::new(&make_path_config(&_tp));

    let actual = resolve(
      &resolver,
      &make_path_config(&_tp).config_home().to_string_lossy(),
      specifier,
    );
    assert!(actual.is_ok());
    let actual = actual.unwrap();
    info!(
      "specifier:{:?},actual:{:?},expect:{:?}",
      specifier, actual, expect,
    );
    assert_eq!(
      Path::new(&actual).normalize().unwrap(),
      Path::new(&expect).normalize().unwrap()
    );
  }

  // net
  {
    let specifier = "net";
    let expect = make_path_config(&_tp)
      .config_home()
      .join("node_modules/net/index.js");
    let expect = expect.to_string_lossy().to_string();

    // Run tests.
    let resolver = FsResolver::new(&make_path_config(&_tp));

    let actual = resolve(
      &resolver,
      &make_path_config(&_tp).config_home().to_string_lossy(),
      specifier,
    );
    assert!(actual.is_ok());
    let actual = actual.unwrap();
    info!(
      "specifier:{:?},actual:{:?},expect:{:?}",
      specifier, actual, expect,
    );
    assert_eq!(
      Path::new(&actual).normalize().unwrap(),
      Path::new(&expect).normalize().unwrap()
    );
  }

  // path
  {
    let specifier = "path";
    let expect = make_path_config(&_tp)
      .config_home()
      .join("node_modules/path/index.js");
    let expect = expect.to_string_lossy().to_string();

    // Run tests.
    let resolver = FsResolver::new(&make_path_config(&_tp));

    let actual = resolve(
      &resolver,
      &make_path_config(&_tp).config_home().to_string_lossy(),
      specifier,
    );
    assert!(actual.is_ok());
    let actual = actual.unwrap();
    info!(
      "specifier:{:?},actual:{:?},expect:{:?}",
      specifier, actual, expect,
    );
    assert_eq!(
      Path::new(&actual).normalize().unwrap(),
      Path::new(&expect).normalize().unwrap()
    );
  }
}

#[cfg(test)]
mod test_static_import {
  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn xdg_config_dir1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
  import * as util from "./util.js";
  util.echo(1);
    "#;

    let p2 = Path::new("util.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    // Prepare $RSVIM_CONFIG:
    // - rsvim.js
    // - util.js
    let _tp = make_configs(vec![(p1, src1), (p2, src2)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let contents = lock!(event_loop.editor.cmdline_text);
      assert!(contents.message_history().is_empty());
    }

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      assert_eq!(Some("1".to_string()), contents.message_history_mut().pop());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn xdg_config_dir2() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
  import util from "./util.js";
  util.echo(1);
    "#;

    let p2 = Path::new("util.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    function echo(value) {
        cmd.echo(value);
    }
    export default { echo };
    "#;

    // Prepare $RSVIM_CONFIG
    // - rsvim.js
    // - util.js
    let _tp = make_configs(vec![(p1, src1), (p2, src2)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      assert_eq!(Some("1".to_string()), contents.message_history_mut().pop());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn xdg_config_dir3() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
  import utils from "utils";
  utils.echo(utils.add(1,2));
    "#;

    let p2 = Path::new("node_modules/utils/lib/echo.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    let p3 = Path::new("node_modules/utils/lib/calc.js");
    let src3: &str = r#"
    export function add(a, b) {
        return a+b;
    }
    "#;

    let p4 = Path::new("node_modules/utils/lib/index.js");
    let src4: &str = r#"
    import {add} from "./calc.js";
    import {echo} from "./echo.js";

    export default {add, echo};
    "#;

    let p5 = Path::new("node_modules/utils/package.json");
    let src5: &str = r#"
{
  "exports": "./lib/index.js"
}
    "#;

    // Prepare $RSVIM_CONFIG:
    // |- rsvim.js
    // |- node_modules/
    //    |- utils/
    //       |- package.json
    //       |- lib/
    //          |- index.js
    //          |- echo.js
    //          |- calc.js
    //
    let _tp = make_configs(vec![
      (p1, src1),
      (p2, src2),
      (p3, src3),
      (p4, src4),
      (p5, src5),
    ]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      assert_eq!(Some("3".to_string()), contents.message_history_mut().pop());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn xdg_config_dir4() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
import { echoA } from './utils/a.js';

echoA(5);
    "#;

    let p2 = Path::new("utils/a.js");
    let src2: &str = r#"
import { echoB } from './b.js';

export function echoA(value) {
  echoB(`A:${value}`);
}
    "#;

    let p3 = Path::new("utils/b.js");
    let src3: &str = r#"
import { echoC } from './c.js';

export function echoB(value) {
  echoC(`B:${value}`);
}
    "#;

    let p4 = Path::new("utils/c.js");
    let src4: &str = r#"
import { echoD } from './d.js';

export function echoC(value) {
  echoD(`C:${value}`);
}
    "#;

    let p5 = Path::new("utils/d.js");
    let src5: &str = r#"
const cmd = Rsvim.cmd;
export function echoD(value) {
  cmd.echo(`D:${value}`);
}
    "#;

    // Prepare $RSVIM_CONFIG
    // |- rsvim.js
    // |- utils/
    //    |- a.js
    //    |- b.js
    //    |- c.js
    //    |- d.js
    //
    let _tp = make_configs(vec![
      (p1, src1),
      (p2, src2),
      (p3, src3),
      (p4, src4),
      (p5, src5),
    ]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      assert_eq!(
        Some("D:C:B:A:5".to_string()),
        contents.message_history_mut().pop()
      );
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn xdg_config_dir5() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
  import utils from "utils";
    "#;

    let p2 = Path::new("node_modules/utils/lib/echo.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    let p3 = Path::new("node_modules/utils/lib/calc.js");
    let src3: &str = r#"
    export function add(a, b) {
        return a+b;
    }
    "#;

    let p4 = Path::new("node_modules/utils/lib/index.js");
    let src4: &str = r#"
    import {add} from "./calc.js";
    import {echo} from "./echo.js";

    echo(add(4,5));
    export default {};
    "#;

    let p5 = Path::new("node_modules/utils/package.json");
    let src5: &str = r#"
{
  "exports": "./lib/index.js"
}
    "#;

    // Prepare $RSVIM_CONFIG:
    // |- rsvim.js
    // |- node_modules/
    //    |- utils/
    //       |- package.json
    //       |- lib/
    //          |- index.js
    //          |- echo.js
    //          |- calc.js
    //
    let _tp = make_configs(vec![
      (p1, src1),
      (p2, src2),
      (p3, src3),
      (p4, src4),
      (p5, src5),
    ]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      assert_eq!(Some("9".to_string()), contents.message_history_mut().pop());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn xdg_config_dir6() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
  import a from "a";
  import b from "b";

  a.echo(6);
  b.echo(6);
    "#;

    let p2 = Path::new("node_modules/utils/index.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    let p3 = Path::new("node_modules/a/index.js");
    let src3: &str = r#"
    import {echo} from "utils";

    export default { echo };
    "#;

    let p4 = Path::new("b/index.js");
    let src4: &str = r#"
    import {echo} from "utils";

    export default {echo};
    "#;

    // Prepare $RSVIM_CONFIG:
    // |- rsvim.js
    // |- b/index.js
    // |- node_modules/
    //    |- utils/index.js
    //    |- a/index.js
    //
    let _tp =
      make_configs(vec![(p1, src1), (p2, src2), (p3, src3), (p4, src4)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(2, contents.message_history().len());
      for _i in 0..2 {
        let actual = contents.message_history_mut().pop();
        assert!(actual.is_some());
        let actual = actual.unwrap();
        assert_eq!(actual, "6");
      }
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn xdg_config_dir7() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
  import a from "a";
  import b from "b";

  a.echo(6);
  b.echo(6);
    "#;

    let p2 = Path::new("utils/index.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    let p3 = Path::new("a/index.js");
    let src3: &str = r#"
    import {echo} from "utils";

    export default { echo };
    "#;

    let p4 = Path::new("node_modules/b/index.js");
    let src4: &str = r#"
    import {echo} from "utils";

    export default {echo};
    "#;

    // Prepare $RSVIM_CONFIG:
    // |- rsvim.js
    // |- utils/index.js
    // |- a/index.js
    // |- node_modules/
    //    |- b/index.js
    //
    let _tp =
      make_configs(vec![(p1, src1), (p2, src2), (p3, src3), (p4, src4)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(2, contents.message_history().len());
      for _i in 0..2 {
        let actual = contents.message_history_mut().pop();
        assert!(actual.is_some());
        let actual = actual.unwrap();
        assert_eq!(actual, "6");
      }
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn home_dir1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new(".rsvim/rsvim.js");
    let src1: &str = r#"
  import * as util from "./util.js";
  util.echo(1);
    "#;

    let p2 = Path::new(".rsvim/util.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    // Prepare $HOME:
    // |- .rsvim/
    //    |- rsvim.js
    //    |- util.js
    let _tp = make_home_configs(vec![(p1, src1), (p2, src2)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    // Before running
    {
      let contents = lock!(event_loop.editor.cmdline_text);
      assert!(contents.message_history().is_empty());
    }

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      assert_eq!(Some("1".to_string()), contents.message_history_mut().pop());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn home_dir2() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new(".rsvim.js");
    let src1: &str = r#"
  import util from "./.rsvim/util.js";
  util.echo(1);
    "#;

    let p2 = Path::new(".rsvim/util.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    function echo(value) {
        cmd.echo(value);
    }
    export default { echo };
    "#;

    // Prepare $HOME:
    // |- .rsvim.js
    // |- .rsvim/
    //    |- util.js
    let _tp = make_home_configs(vec![(p1, src1), (p2, src2)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      assert_eq!(Some("1".to_string()), contents.message_history_mut().pop());
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn home_dir3() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new(".rsvim/rsvim.js");
    let src1: &str = r#"
  import a from "a";
  import b from "b";
  a.echo(1);
  b.echo(2);
    "#;

    let p2 = Path::new(".rsvim/node_modules/a/index.js");
    let src2: &str = r#"
    import {echo} from "util";
    export default { echo };
    "#;

    let p3 = Path::new(".rsvim/node_modules/b/index.js");
    let src3: &str = r#"
    import {echo} from "util";
    export default { echo };
    "#;

    let p4 = Path::new(".rsvim/node_modules/util/index.js");
    let src4: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    // Prepare $HOME:
    // |- .rsvim/
    //    |- rsvim.js
    //    |- node_modules/
    //       |- a/index.js
    //       |- b/index.js
    //       |- util/index.js
    let _tp =
      make_home_configs(vec![(p1, src1), (p2, src2), (p3, src3), (p4, src4)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      assert_eq!(2, n);
      for _i in 0..n {
        let actual = contents.message_history_mut().pop();
        assert!(actual.is_some());
        let actual = actual.unwrap();
        assert!(actual == "1" || actual == "2");
      }
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn home_dir4() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new(".rsvim/rsvim.js");
    let src1: &str = r#"
  import a from "a";
  import b from "b";
  a.echo(1);
  b.echo(2);
    "#;

    let p2 = Path::new(".rsvim/a/index.js");
    let src2: &str = r#"
    import {echo} from "util";
    export default { echo };
    "#;

    let p2_2 = Path::new(".rsvim/a/package.json");
    let src2_2: &str = r#"
    {
      "exports": "./index.js"
    }
    "#;

    let p3 = Path::new(".rsvim/b/index.js");
    let src3: &str = r#"
    import {echo} from "util";
    export default { echo };
    "#;

    let p3_2 = Path::new(".rsvim/b/package.json");
    let src3_2: &str = r#"
    {
      "exports": "./index.js"
    }
    "#;

    let p4 = Path::new(".rsvim/util/index.js");
    let src4: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    let p4_2 = Path::new(".rsvim/util/package.json");
    let src4_2: &str = r#"
    {
      "exports": "./index.js"
    }
    "#;

    // Prepare $HOME:
    // |- .rsvim/
    //    |- rsvim.js
    //    |- a/index.js
    //    |- b/index.js
    //    |- util/index.js
    let _tp = make_home_configs(vec![
      (p1, src1),
      (p2, src2),
      (p2_2, src2_2),
      (p3, src3),
      (p3_2, src3_2),
      (p4, src4),
      (p4_2, src4_2),
    ]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      info!("home_dir3 n:{:?}", n);
      assert_eq!(2, n);
      for i in 0..n {
        let actual = contents.message_history_mut().pop();
        info!("home_dir3 i:{:?},actual:{:?}", i, actual);
        assert!(actual.is_some());
        let actual = actual.unwrap();
        assert!(actual == "1" || actual == "2");
      }
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn home_dir_failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new(".rsvim.js");
    let src1: &str = r#"
import { echoA } from './utils/a.js';

echoA(5);
    "#;

    let p2 = Path::new(".rsvim/utils/a.js");
    let src2: &str = r#"
const cmd = Rsvim.cmd;
export function echoA(value) {
  cmd.echo(`A:${value}`);
}
    "#;

    // Prepare $HOME
    // |- .rsvim.js
    // |- .rsvim/
    //    |- utils/
    //       |- a.js
    //
    let _tp = make_home_configs(vec![(p1, src1), (p2, src2)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      let actual = contents.message_history_mut().pop();
      info!("actual:{:?}", actual);
      assert!(actual.is_some());
      let actual = actual.unwrap();
      assert!(actual.contains(
        "Uncaught ReferenceError: Error resolving module './utils/a.js' from '"
      ));
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn home_dir5() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new(".rsvim/rsvim.js");
    let src1: &str = r#"
  import a from "a";
  import b from "b";
  a.echo(1);
  b.echo(2);
    "#;

    let p2 = Path::new(".rsvim/a/index.js");
    let src2: &str = r#"
    import {echo} from "util";
    export default { echo };
    "#;
    let p2_2 = Path::new(".rsvim/a/package.json");
    let src2_2: &str = r#"
    {
      "exports": "./index.js"
    }
    "#;

    let p3 = Path::new(".rsvim/node_modules/b/index.js");
    let src3: &str = r#"
    import {echo} from "util";
    export default { echo };
    "#;
    let p3_2 = Path::new(".rsvim/node_modules/b/package.json");
    let src3_2: &str = r#"
    {
      "exports": "./index.js"
    }
    "#;

    let p4 = Path::new(".rsvim/util/index.js");
    let src4: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;
    let p4_2 = Path::new(".rsvim/util/package.json");
    let src4_2: &str = r#"
    {
      "exports": "./index.js"
    }
    "#;

    // Prepare $HOME:
    // |- .rsvim/
    //    |- rsvim.js
    //    |- a/index.js
    //    |- util/index.js
    //    |- node_modules/
    //       |- b/index.js
    let _tp = make_home_configs(vec![
      (p1, src1),
      (p2, src2),
      (p2_2, src2_2),
      (p3, src3),
      (p3_2, src3_2),
      (p4, src4),
      (p4_2, src4_2),
    ]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      info!("home_dir4 n:{:?}", n);
      assert_eq!(2, n);
      for i in 0..n {
        let actual = contents.message_history_mut().pop();
        info!("home_dir4 i:{:?},actual:{:?}", i, actual);
        assert!(actual.is_some());
        let actual = actual.unwrap();
        assert!(actual == "1" || actual == "2");
      }
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn home_dir6() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new(".rsvim/rsvim.js");
    let src1: &str = r#"
  import a from "a";
  import b from "b";
  a.echo(1);
  b.echo(2);
    "#;

    let p2 = Path::new(".rsvim/node_modules/a/index.js");
    let src2: &str = r#"
    import {echo} from "util";
    export default { echo };
    "#;

    let p3 = Path::new(".rsvim/b/index.js");
    let src3: &str = r#"
    import {echo} from "util";
    export default { echo };
    "#;

    let p4 = Path::new(".rsvim/node_modules/util/index.js");
    let src4: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    // Prepare $HOME:
    // |- .rsvim/
    //    |- rsvim.js
    //    |- b/index.js
    //    |- node_modules/
    //       |- a/index.js
    //       |- util/index.js
    let _tp =
      make_home_configs(vec![(p1, src1), (p2, src2), (p3, src3), (p4, src4)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      let n = contents.message_history().len();
      info!("home_dir5 n:{:?}", n);
      assert_eq!(2, n);
      for i in 0..n {
        let actual = contents.message_history_mut().pop();
        info!("home_dir5 i:{:?},actual:{:?}", i, actual);
        assert!(actual.is_some());
        let actual = actual.unwrap();
        assert!(actual == "1" || actual == "2");
      }
    }

    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn home_dir_failed2() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new(".rsvim.js");
    let src1: &str = r#"
  import utils from "./.rsvim/utils";
  utils.echo(utils.add(1,2));
    "#;

    let p2 = Path::new(".rsvim/utils/lib/echo.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    let p3 = Path::new(".rsvim/utils/lib/calc.js");
    let src3: &str = r#"
    export function add(a, b) {
        return a+b;
    }
    "#;

    let p4 = Path::new(".rsvim/utils/lib/index.js");
    let src4: &str = r#"
    import {add} from "./calc.js";
    import {echo} from "./echo.js";

    export default {add, echo};
    "#;

    let p5 = Path::new(".rsvim/utils/package.json");
    let src5: &str = r#"
{
  "exports": "./lib/index.js"
}
    "#;

    // Prepare $HOME:
    // |- .rsvim.js
    // |- .rsvim/
    //    |- utils/
    //       |- package.json
    //       |- lib/
    //          |- index.js
    //          |- echo.js
    //          |- calc.js
    //
    let _tp = make_home_configs(vec![
      (p1, src1),
      (p2, src2),
      (p3, src3),
      (p4, src4),
      (p5, src5),
    ]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      let actual = contents.message_history_mut().pop();
      info!("actual:{:?}", actual);
      assert!(actual.is_some());
      let actual = actual.unwrap();
      assert!(actual.contains(
        "Uncaught ReferenceError: Error resolving module './.rsvim/utils' from '"
      ));
    }

    Ok(())
  }
}

#[cfg(test)]
mod test_import_meta {
  use super::*;
  use url::Url;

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

  fn file_url(path: &Path) -> IoResult<Url> {
    Ok(
      Url::from_file_path(path.canonicalize()?).expect("absolute fixture path"),
    )
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn file_metadata_uses_urls_and_native_paths() -> IoResult<()> {
    test_log_init();

    let entry = r#"
import { meta } from './utils/a%20%23%25.js';
for (const m of [import.meta, meta]) {
  Rsvim.cmd.echo(m.url);
  Rsvim.cmd.echo(m.filename);
  Rsvim.cmd.echo(m.dirname);
  Rsvim.cmd.echo(String(m.main));
}
Rsvim.cmd.echo(import.meta.resolve('./utils/a%20%23%25.js'));
"#;
    let dependency = Path::new("utils/a #%.js");
    let root = make_configs(vec![
      (Path::new("rsvim.js"), entry),
      (dependency, "export const meta = import.meta;"),
    ]);
    let config = make_path_config(&root);
    let home = config.config_home();
    let main_url = file_url(&home.join("rsvim.js"))?;
    let dep_url = file_url(&home.join(dependency))?;
    let mut expected = Vec::new();
    for (url, main) in [(&main_url, true), (&dep_url, false)] {
      let path = url.to_file_path().unwrap();
      expected.extend([
        url.to_string(),
        path.display().to_string(),
        path.parent().unwrap().display().to_string(),
        main.to_string(),
      ]);
    }
    expected.push(dep_url.to_string());
    assert_eq!(config_messages(&root).await?, expected);
    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn inline_module_url_drops_dot_segments() {
    test_log_init();

    // `missing/` does not exist, so the name cannot be canonicalized and
    // `declare` falls back to a lexical absolute path.
    let mut js = crate::tests::js::make_js_runtime();
    let result = js.runtime.execute_module(
      "missing/./../inline.js",
      Some("throw new Error(import.meta.url);"),
    );
    let Err(TheErr::JsError(err)) = result else {
      panic!("expected a javascript error, got {result:?}");
    };
    let expected =
      Url::from_file_path(std::env::current_dir().unwrap().join("inline.js"))
        .unwrap();
    assert_eq!(err.message, format!("Error: {expected}"));
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn resolve_missing_relative_file_without_loading_it() -> IoResult<()> {
    test_log_init();

    let importer = r#"
const url = import.meta.resolve('./not here.js?q#frag');
Rsvim.cmd.echo(url);
import(url).then(
  () => Rsvim.cmd.echo('unexpectedly loaded'),
  () => Rsvim.cmd.echo('missing on import')
);
"#;
    let root = make_configs(vec![
      (Path::new("rsvim.js"), "import './nested/importer.js';"),
      (Path::new("nested/importer.js"), importer),
    ]);
    let config = make_path_config(&root);
    let url = file_url(&config.config_home().join("nested/importer.js"))?
      .join("not%20here.js?q#frag")
      .unwrap();
    assert_eq!(
      config_messages(&root).await?,
      [url.as_str(), "missing on import"]
    );
    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn query_and_fragment_are_part_of_module_identity() -> IoResult<()> {
    test_log_init();

    let entry = r#"
import * as first from './same.js?a#one';
const echo = value => Rsvim.cmd.echo(value);
async function check() {
  const resolved = import.meta.resolve('./same.js?b#one');
  const otherQuery = await import(resolved);
  const otherFragment = await import('./same.js?a#two');
  echo(first.url);
  echo(resolved);
  echo(otherQuery.url);
  echo(otherFragment.url);
  echo(`distinct: ${new Set([first, otherQuery, otherFragment]).size}`);
  echo(`cached by URL: ${first === await import(first.url)}`);
  echo(`cached by relative specifier: ${otherQuery === await import('./same.js?b#one')}`);
  echo(String(globalThis.loads));
}
check();
"#;
    let module = r#"
globalThis.loads = (globalThis.loads ?? 0) + 1;
export const url = import.meta.url;
"#;
    let root = make_configs(vec![
      (Path::new("rsvim.js"), entry),
      (Path::new("same.js"), module),
    ]);
    let path = make_path_config(&root).config_home().join("same.js");
    let url = file_url(&path)?;
    assert_eq!(
      config_messages(&root).await?,
      [
        format!("{url}?a#one"),
        format!("{url}?b#one"),
        format!("{url}?b#one"),
        format!("{url}?a#two"),
        "distinct: 3".to_string(),
        "cached by URL: true".to_string(),
        "cached by relative specifier: true".to_string(),
        "3".to_string(),
      ]
    );
    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn package_exports_target_keeps_query_and_fragment() -> IoResult<()> {
    test_log_init();

    let entry = r#"
import value from 'pkg';
import { url as patternUrl } from 'pkg/pattern/a';
Rsvim.cmd.echo(value);
Rsvim.cmd.echo(import.meta.resolve('pkg'));
Rsvim.cmd.echo(patternUrl);
"#;
    let target = Path::new("node_modules/pkg/a.js");
    let root = make_configs(vec![
      (Path::new("rsvim.js"), entry),
      (
        Path::new("node_modules/pkg/package.json"),
        r#"{"exports":{".":"./a.js","./pattern/*":"./*.js?via=pattern#target"}}"#,
      ),
      (
        target,
        "export default 'a'; export const url = import.meta.url;",
      ),
    ]);
    let url = file_url(&make_path_config(&root).config_home().join(target))?;
    let pattern_url = format!("{url}?via=pattern#target");
    assert_eq!(
      config_messages(&root).await?,
      ["a", url.as_str(), &pattern_url]
    );
    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  #[cfg(target_family = "unix")]
  async fn symlinked_config_entry_uses_real_path() -> IoResult<()> {
    test_log_init();

    // Like Node.js without `--preserve-symlinks-main`, a symlinked config
    // entry is identified by its real path, so its relative imports resolve
    // from the link target's directory.
    let entry = r#"
import { who } from './local.js';
import pkg from 'pkg';
Rsvim.cmd.echo(who);
Rsvim.cmd.echo(pkg);
Rsvim.cmd.echo(import.meta.url);
Rsvim.cmd.echo(import.meta.filename);
Rsvim.cmd.echo(import.meta.dirname);
Rsvim.cmd.echo(String(import.meta.main));
Rsvim.cmd.echo(import.meta.resolve('./local.js'));
"#;
    let root = make_configs(vec![
      (Path::new("rsvim.js"), ""),
      (Path::new("local.js"), "export const who = 'config home';"),
      // Bare imports still fall back to the config home's node_modules.
      (
        Path::new("node_modules/pkg/package.json"),
        r#"{"exports":"./index.js"}"#,
      ),
      (
        Path::new("node_modules/pkg/index.js"),
        "export default 'config home pkg';",
      ),
    ]);
    let dotfiles = root.path().join("dotfiles");
    std::fs::create_dir_all(&dotfiles)?;
    std::fs::write(dotfiles.join("rsvim.js"), entry)?;
    std::fs::write(
      dotfiles.join("local.js"),
      "export const who = 'link target';",
    )?;
    let link = make_path_config(&root).config_entry().clone().unwrap();
    std::fs::remove_file(&link)?;
    std::os::unix::fs::symlink(dotfiles.join("rsvim.js"), &link)?;

    let entry_url = file_url(&dotfiles.join("rsvim.js"))?;
    let entry_path = entry_url.to_file_path().unwrap();
    let local_url = file_url(&dotfiles.join("local.js"))?;
    assert_eq!(
      config_messages(&root).await?,
      [
        "link target".to_string(),
        "config home pkg".to_string(),
        entry_url.to_string(),
        entry_path.display().to_string(),
        entry_path.parent().unwrap().display().to_string(),
        "true".to_string(),
        local_url.to_string(),
      ]
    );
    Ok(())
  }

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn resolve_failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
const cmd = Rsvim.cmd;
const process = Rsvim.process;
setTimeout(() => {
  try {
    const url1 = import.meta.resolve(undefined);
    cmd.echo(url1);
  } catch(e) {
    cmd.echo(e);
  }

  try {
    const url2 = import.meta.resolve(null);
    cmd.echo(url2);
  } catch(e) {
    cmd.echo(e);
  }

  try {
    const url3 = import.meta.resolve();
    cmd.echo(url3);
  } catch(e) {
    cmd.echo(e);
  }

  process.exit();
}, 1);
    "#;

    // Prepare $RSVIM_CONFIG
    // |- rsvim.js
    //
    let _tp = make_configs(vec![(p1, src1)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(3, contents.message_history().len());

      let url1 = contents.message_history_mut().pop();
      assert!(url1.is_some());
      let actual = url1.unwrap();
      info!("url1:{:?}", actual);
      assert!(actual.contains("TypeError: Module `undefined` not found"));

      let url2 = contents.message_history_mut().pop();
      assert!(url2.is_some());
      let actual = url2.unwrap();
      info!("url2:{:?}", actual);
      assert!(actual.contains("TypeError: Module `null` not found"));

      let url3 = contents.message_history_mut().pop();
      assert!(url3.is_some());
      let actual = url3.unwrap();
      info!("url3:{:?}", actual);
      assert!(actual.contains("TypeError: Not enough arguments specified"));
    }

    Ok(())
  }
}

#[cfg(test)]
mod test_require {
  use super::*;

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn failed1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
    const util = require("./util.js");
    util.echo(1);
    "#;

    let p2 = Path::new("util.js");
    let src2: &str = r#"
    const cmd = Rsvim.cmd;
    export function echo(value) {
        cmd.echo(value);
    }
    "#;

    // Prepare $RSVIM_CONFIG:
    // - rsvim.js
    // - util.js
    let _tp = make_configs(vec![(p1, src1), (p2, src2)]);

    let mut event_loop =
      make_event_loop(terminal_cols, terminal_rows, CliOptions::empty(), &_tp);

    event_loop.init()?;
    event_loop
      ._run_mock_operations(MockOperationReader::new(mocked_ops))
      .await?;
    event_loop.shutdown()?;

    // After running
    {
      let mut contents = lock!(event_loop.editor.cmdline_text);
      assert_eq!(1, contents.message_history().len());
      let actual = contents.message_history_mut().pop();
      assert!(actual.is_some());
      let actual = actual.unwrap();
      assert!(
        actual.contains("Uncaught ReferenceError: require is not defined")
      );
    }

    Ok(())
  }
}
