//! Temporary filesystem fixtures for tests.

#[cfg(not(windows))]
pub use assert_fs::NamedTempFile;
use assert_fs::fixture::ChildPath;
use assert_fs::fixture::FixtureError;
#[cfg(windows)]
use assert_fs::fixture::FixtureKind;
use assert_fs::prelude::PathChild;
#[cfg(windows)]
use std::ffi::OsStr;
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

  /// Returns a child path without creating it on disk.
  pub fn child<P: AsRef<Path>>(&self, path: P) -> ChildPath {
    PathChild::child(self, path)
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

/// A named file fixture in a unique directory under `./.tmp`.
#[cfg(windows)]
pub struct NamedTempFile {
  dir: assert_fs::TempDir,
  file: ChildPath,
}

#[cfg(windows)]
impl NamedTempFile {
  /// Creates the parent directory, leaving the file absent until written.
  ///
  /// # Errors
  /// Returns a fixture error if the directory cannot be created.
  pub fn new<S: AsRef<OsStr>>(name: S) -> Result<Self, FixtureError> {
    let dir = TempDir::new()?.0;
    let file = dir.child(Path::new(name.as_ref()));
    Ok(Self { dir, file })
  }

  /// Returns the path to the temporary file.
  pub fn path(&self) -> &Path {
    self.file.path()
  }

  /// Removes the file and its temporary directory.
  ///
  /// # Errors
  /// Returns a fixture error if cleanup fails.
  pub fn close(self) -> Result<(), FixtureError> {
    self.dir.close()
  }
}

#[cfg(windows)]
impl std::fmt::Debug for NamedTempFile {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_tuple("NamedTempFile").field(&self.path()).finish()
  }
}

#[cfg(windows)]
impl AsRef<Path> for NamedTempFile {
  fn as_ref(&self) -> &Path {
    self.path()
  }
}

#[cfg(windows)]
impl Deref for NamedTempFile {
  type Target = ChildPath;

  fn deref(&self) -> &Self::Target {
    &self.file
  }
}
