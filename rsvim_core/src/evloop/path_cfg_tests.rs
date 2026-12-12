use crate::evloop::path_cfg::PathConfig;
use crate::tests::log::init as test_log_init;
use crate::tests::tmp::TempDir;
use std::io::Write;

#[test]
fn test1() {
  test_log_init();

  let root = TempDir::new().unwrap();
  let home_dir = root.join("home");
  let xdg_config_home = root.join("xdg_config_home");
  let xdg_cache_home = root.join("xdg_cache_home");
  let xdg_data_home = root.join("xdg_data_home");

  // Prepare config home/entry
  {
    std::fs::create_dir_all(xdg_config_home.join("rsvim")).unwrap();
    let mut config_entry =
      std::fs::File::create(xdg_config_home.join("rsvim").join("rsvim.js"))
        .unwrap();
    config_entry.write_all(b"hello").unwrap();
    config_entry.flush().unwrap();
  }

  let path_config = PathConfig::from_dirs(
    xdg_config_home.clone(),
    home_dir.clone(),
    xdg_cache_home.clone(),
    xdg_data_home.clone(),
  );

  assert_eq!(*path_config.config_home(), xdg_config_home.join("rsvim"));

  assert!(path_config.config_entry().is_some());
  assert_eq!(
    path_config.config_entry().clone().unwrap(),
    xdg_config_home.join("rsvim").join("rsvim.js")
  );

  if cfg!(target_family = "windows") {
    assert_eq!(
      path_config.cache_home().to_path_buf(),
      xdg_cache_home.join("rsvim-cache")
    );
    assert_eq!(
      path_config.data_home().to_path_buf(),
      xdg_data_home.join("rsvim-data")
    );
  } else {
    assert_eq!(
      path_config.cache_home().to_path_buf(),
      xdg_cache_home.join("rsvim")
    );
    assert_eq!(
      path_config.data_home().to_path_buf(),
      xdg_data_home.join("rsvim")
    );
  }
}

#[test]
fn test2() {
  test_log_init();

  let root = TempDir::new().unwrap();
  let home_dir = root.join("home");
  let xdg_config_home = root.join("xdg_config_home");
  let xdg_cache_home = root.join("xdg_cache_home");
  let xdg_data_home = root.join("xdg_data_home");

  // Prepare config home/entry
  {
    std::fs::create_dir_all(home_dir.join(".rsvim")).unwrap();
    let mut config_entry =
      std::fs::File::create(home_dir.join(".rsvim").join("rsvim.js")).unwrap();
    config_entry.write_all(b"hello").unwrap();
    config_entry.flush().unwrap();
  }

  let path_config = PathConfig::from_dirs(
    xdg_config_home.clone(),
    home_dir.clone(),
    xdg_cache_home.clone(),
    xdg_data_home.clone(),
  );

  assert_eq!(*path_config.config_home(), home_dir.join(".rsvim"));

  assert!(path_config.config_entry().is_some());
  assert_eq!(
    path_config.config_entry().clone().unwrap(),
    home_dir.join(".rsvim").join("rsvim.js")
  );

  if cfg!(target_family = "windows") {
    assert_eq!(
      path_config.cache_home().to_path_buf(),
      xdg_cache_home.join("rsvim-cache")
    );
    assert_eq!(
      path_config.data_home().to_path_buf(),
      xdg_data_home.join("rsvim-data")
    );
  } else {
    assert_eq!(
      path_config.cache_home().to_path_buf(),
      xdg_cache_home.join("rsvim")
    );
    assert_eq!(
      path_config.data_home().to_path_buf(),
      xdg_data_home.join("rsvim")
    );
  }
}

#[test]
fn test3() {
  test_log_init();

  let root = TempDir::new().unwrap();
  let home_dir = root.join("home");
  let xdg_config_home = root.join("xdg_config_home");
  let xdg_cache_home = root.join("xdg_cache_home");
  let xdg_data_home = root.join("xdg_data_home");

  // Prepare config home/entry
  {
    std::fs::create_dir_all(home_dir.join(".rsvim")).unwrap();
    let mut config_entry =
      std::fs::File::create(home_dir.join(".rsvim.js")).unwrap();
    config_entry.write_all(b"hello").unwrap();
    config_entry.flush().unwrap();
  }

  let path_config = PathConfig::from_dirs(
    xdg_config_home.clone(),
    home_dir.clone(),
    xdg_cache_home.clone(),
    xdg_data_home.clone(),
  );

  assert_eq!(*path_config.config_home(), home_dir.join(".rsvim"));

  assert!(path_config.config_entry().is_some());
  assert_eq!(
    path_config.config_entry().clone().unwrap(),
    home_dir.join(".rsvim.js")
  );

  if cfg!(target_family = "windows") {
    assert_eq!(
      path_config.cache_home().to_path_buf(),
      xdg_cache_home.join("rsvim-cache")
    );
    assert_eq!(
      path_config.data_home().to_path_buf(),
      xdg_data_home.join("rsvim-data")
    );
  } else {
    assert_eq!(
      path_config.cache_home().to_path_buf(),
      xdg_cache_home.join("rsvim")
    );
    assert_eq!(
      path_config.data_home().to_path_buf(),
      xdg_data_home.join("rsvim")
    );
  }
}
