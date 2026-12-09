use super::fs_loader::*;
use crate::cli::CliOptions;
use crate::prelude::*;
use crate::tests::evloop::*;
use crate::tests::log::init as test_log_init;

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
  let loader = FsLoader::new();

  let actual = resolver.resolve(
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, &specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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

  let actual = resolver.resolve(&base, &specifier);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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

  let actual = resolver.resolve(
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, &specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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

  let actual = resolver.resolve(&base, specifier);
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

  let actual = resolver.resolve(&base, &specifier);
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

  let actual = resolver.resolve(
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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

  let actual = resolver.resolve(&base, specifier);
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
  //
  // let actual_module1 = loader.load(&actual);
  // assert!(actual_module1.is_ok());
  // assert_eq!(actual_module1.unwrap(), src);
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

  let actual = resolver.resolve(&base, specifier);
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
  //
  // let actual_module1 = loader.load(&actual);
  // assert!(actual_module1.is_ok());
  // assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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
  let loader = FsLoader::new();

  let actual = resolver.resolve(&base, specifier);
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

  let actual_module1 = loader.load(&actual);
  assert!(actual_module1.is_ok());
  assert_eq!(actual_module1.unwrap(), src);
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

  let actual = resolver.resolve(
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
    let actual = resolver.resolve(&config_home.to_string_lossy(), "dual");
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
  let actual = resolver.resolve(&base.to_string_lossy(), "#alias");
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
  let actual = resolver.resolve(&from_host.to_string_lossy(), "dep");
  assert!(actual.is_ok(), "actual:{actual:?}");
  assert_eq!(
    Path::new(&actual.unwrap()).normalize().unwrap(),
    config_home
      .join("node_modules/host/node_modules/dep/index.js")
      .normalize()
      .unwrap()
  );

  // From config home, falls back to top level `node_modules`.
  let actual = resolver.resolve(&config_home.to_string_lossy(), "dep");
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
    let loader = FsLoader::new();

    let actual = resolver.resolve(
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

    let actual_module1 = loader.load(&actual);
    assert!(actual_module1.is_ok());
    assert_eq!(actual_module1.unwrap(), src);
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
    let loader = FsLoader::new();

    let actual = resolver.resolve(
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

    let actual_module1 = loader.load(&actual);
    assert!(actual_module1.is_ok());
    assert_eq!(actual_module1.unwrap(), src);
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
    let loader = FsLoader::new();

    let actual = resolver.resolve(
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

    let actual_module1 = loader.load(&actual);
    assert!(actual_module1.is_ok());
    assert_eq!(actual_module1.unwrap(), src);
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
    let loader = FsLoader::new();

    let actual = resolver.resolve(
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

    let actual_module1 = loader.load(&actual);
    assert!(actual_module1.is_ok());
    assert_eq!(actual_module1.unwrap(), src);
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

  #[tokio::test]
  #[cfg_attr(miri, ignore)]
  async fn property1() -> IoResult<()> {
    test_log_init();

    let terminal_cols = 10_u16;
    let terminal_rows = 10_u16;
    let mocked_ops = vec![MockOperation::WaitIdle];

    let p1 = Path::new("rsvim.js");
    let src1: &str = r#"
const cmd = Rsvim.cmd;
const process = Rsvim.process;
import { echoUrl, echoFileName, echoDirName, echoMain } from './utils/a.js';

setTimeout(() => {
  const url = import.meta.url;
  echoUrl(url);

  const filename = import.meta.filename;
  echoFileName(filename);

  const dirname = import.meta.dirname;
  echoDirName(dirname);

  const isMain = import.meta.main;
  echoMain(isMain);

  const resolvedModulePath = import.meta.resolve("./utils/a.js");
  cmd.echo(resolvedModulePath);
  process.exit();
}, 1);
    "#;

    let p2 = Path::new("utils/a.js");
    let src2: &str = r#"
const cmd = Rsvim.cmd;
export function echoUrl(value) {
  const url = import.meta.url;
  cmd.echo(`${url}:${value}`);
}

export function echoFileName(value) {
  const filename = import.meta.filename;
  cmd.echo(`${filename}:${value}`);
}

export function echoDirName(value) {
  const dirname = import.meta.dirname;
  cmd.echo(`${dirname}:${value}`);
}

export function echoMain(value) {
  const isMain = import.meta.main;
  cmd.echo(`${isMain}:${value}`);
}
    "#;

    // Prepare $RSVIM_CONFIG
    // |- rsvim.js
    // |- utils/
    //    |- a.js
    //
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
      assert_eq!(5, contents.message_history().len());

      let url = contents.message_history_mut().pop();
      assert!(url.is_some());
      let actual = url.unwrap();
      info!("url:{:?}", actual);
      info!(
        "path_cfg config_entry:{:?}, config_home:{:?}",
        make_path_config(&_tp).config_entry(),
        make_path_config(&_tp).config_home()
      );
      assert!(
        actual.contains(
          &make_path_config(&_tp)
            .config_entry()
            .as_ref()
            .unwrap()
            .to_string_lossy()
            .to_string(),
        ) && actual.contains(
          &make_path_config(&_tp)
            .config_home()
            .join("utils")
            .join("a.js")
            .to_string_lossy()
            .to_string()
        ) && actual
          .match_indices("file://")
          .map(|(i, _)| i)
          .collect::<Vec<_>>()
          .len()
          == 2
      );

      let filename = contents.message_history_mut().pop();
      assert!(filename.is_some());
      let actual = filename.unwrap();
      info!("filename:{:?}", actual);
      assert!(
        actual.contains(
          &make_path_config(&_tp)
            .config_entry()
            .as_ref()
            .unwrap()
            .to_string_lossy()
            .to_string()
        ) && actual.contains(
          &make_path_config(&_tp)
            .config_home()
            .join("utils")
            .join("a.js")
            .to_string_lossy()
            .to_string()
        )
      );

      let dirname = contents.message_history_mut().pop();
      assert!(dirname.is_some());
      let actual = dirname.unwrap();
      info!("dirname:{:?}", actual);
      assert!(
        actual.contains(
          &make_path_config(&_tp)
            .config_home()
            .to_string_lossy()
            .to_string()
        ) && actual.contains(
          &make_path_config(&_tp)
            .config_home()
            .join("utils")
            .to_string_lossy()
            .to_string()
        )
      );

      let is_main = contents.message_history_mut().pop();
      assert!(is_main.is_some());
      let actual = is_main.unwrap();
      info!("main:{:?}", actual);
      assert_eq!(actual, "false:true");

      let resolved_module_path = contents.message_history_mut().pop();
      assert!(resolved_module_path.is_some());
      let actual = resolved_module_path.unwrap();
      info!("resolve:{:?}", actual);
      assert!(
        actual.contains(
          &make_path_config(&_tp)
            .config_home()
            .join("utils")
            .join("a.js")
            .to_string_lossy()
            .to_string()
        )
      );
    }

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
