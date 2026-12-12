//! Temporary filesystem fixtures for tests.

use assert_fs::fixture::ChildPath;
use assert_fs::fixture::FixtureError;
#[cfg(windows)]
use assert_fs::fixture::FixtureKind;
use assert_fs::prelude::PathChild;
use std::ops::Deref;
use std::path::Path;

/// A temporary directory that is removed when dropped.
#[derive(Debug)]
pub struct TempDir(assert_fs::TempDir);

impl TempDir {
  /// Creates a temporary directory under `./.tmp` on Windows or in the system
  /// temp directory on other platforms.
  ///
  /// # Errors
  ///
  /// Returns a fixture error if the directory cannot be created.
  pub fn new() -> Result<Self, FixtureError> {
    #[cfg(windows)]
    let temp = {
      // The system temp directory may not be writable by the test process.
      let root = Path::new(".tmp");
      std::fs::create_dir_all(root)
        .map_err(|_| FixtureError::new(FixtureKind::CreateDir))?;
      assert_fs::TempDir::new_in(root)
    };
    #[cfg(not(windows))]
    let temp = assert_fs::TempDir::new();

    temp.map(Self)
  }

  /// Returns the path to the temporary directory.
  pub fn path(&self) -> &Path {
    self.0.path()
  }
}

impl AsRef<Path> for TempDir {
  fn as_ref(&self) -> &Path {
    self.path()
  }
}

impl Deref for TempDir {
  type Target = Path;

  fn deref(&self) -> &Self::Target {
    self.path()
  }
}

impl PathChild for TempDir {
  fn child<P: AsRef<Path>>(&self, path: P) -> ChildPath {
    self.0.child(path)
  }
}
