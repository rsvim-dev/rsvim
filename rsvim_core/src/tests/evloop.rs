use crate::cli::CliOptions;
use crate::evloop::Evloop;
use crate::evloop::path_cfg::PathConfig;
use crate::prelude::*;
use crate::state::ops::Operation;
use assert_fs::prelude::*;
use crossterm::event::Event;
use futures::Stream;
use futures::StreamExt;
use std::cell::RefCell;
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;
use std::thread_local;

#[derive(Debug)]
pub struct TempConfigDir {
  pub home_dir: assert_fs::TempDir,
  pub xdg_config_home: assert_fs::TempDir,
  pub xdg_cache_home: assert_fs::TempDir,
  pub xdg_data_home: assert_fs::TempDir,
}

/// The base directories of a [`TempConfigDir`], i.e. the inputs of a
/// [`PathConfig`].
#[derive(Debug, Clone)]
struct TempBaseDirs {
  home_dir: PathBuf,
  xdg_config_home: PathBuf,
  xdg_cache_home: PathBuf,
  xdg_data_home: PathBuf,
}

impl TempBaseDirs {
  fn path_config(&self) -> PathConfig {
    PathConfig::from_dirs(
      self.xdg_config_home.clone(),
      self.home_dir.clone(),
      self.xdg_cache_home.clone(),
      self.xdg_data_home.clone(),
    )
  }
}

thread_local! {
  /// The base directories of the most recently created temp config, so
  /// [`make_event_loop`] can build the event loop's path config without every
  /// call site passing it through.
  static TEMP_BASE_DIRS: RefCell<Option<TempBaseDirs>> = const { RefCell::new(None) };
}

impl TempConfigDir {
  pub fn create() -> Self {
    let temp_dirs = TempConfigDir {
      home_dir: assert_fs::TempDir::new().unwrap(),
      xdg_config_home: assert_fs::TempDir::new().unwrap(),
      xdg_cache_home: assert_fs::TempDir::new().unwrap(),
      xdg_data_home: assert_fs::TempDir::new().unwrap(),
    };
    TEMP_BASE_DIRS.with_borrow_mut(|p| *p = Some(temp_dirs.base_dirs()));
    temp_dirs
  }

  fn base_dirs(&self) -> TempBaseDirs {
    TempBaseDirs {
      home_dir: self.home_dir.to_path_buf(),
      xdg_config_home: self.xdg_config_home.to_path_buf(),
      xdg_cache_home: self.xdg_cache_home.to_path_buf(),
      xdg_data_home: self.xdg_data_home.to_path_buf(),
    }
  }

  /// The path config these directories describe, *as of now*.
  ///
  /// It is recomputed on every call: which config home/entry wins depends on
  /// which `rsvim.js` files exist, and tests create those after the
  /// directories.
  pub fn path_config(&self) -> PathConfig {
    self.base_dirs().path_config()
  }
}

pub fn make_configs(sources: Vec<(&Path, &str)>) -> TempConfigDir {
  let tp = TempConfigDir::create();

  for (path, src) in sources.iter() {
    let path = tp.xdg_config_home.child("rsvim").child(path);
    path.touch().unwrap();
    std::fs::write(path, src).unwrap();
  }

  tp
}

pub fn make_home_configs(sources: Vec<(&Path, &str)>) -> TempConfigDir {
  let tp = TempConfigDir::create();

  for (path, src) in sources.iter() {
    let path = tp.home_dir.child(path);
    path.touch().unwrap();
    std::fs::write(path, src).unwrap();
  }

  tp
}

pub fn make_event_loop(
  terminal_cols: u16,
  terminal_rows: u16,
  cli_opts: CliOptions,
) -> Evloop {
  // Resolved here, after the test wrote its config files, not when the
  // directories were created.
  let path_config = TEMP_BASE_DIRS.with_borrow(|p| {
    p.as_ref()
      .expect("TempConfigDir::create must run before make_event_loop")
      .path_config()
  });
  Evloop::new_mock(cli_opts, terminal_cols, terminal_rows, path_config).unwrap()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MockEvent {
  /// Normal keyboard event
  Event(Event),

  /// Sleep for a specific amount of time.
  SleepFor(Duration),

  /// End the input stream and discard the remaining steps.
  Exit,
}

pub type MockEventReader = MockReader<IoResult<Event>>;

impl MockEventReader {
  pub fn new(events: Vec<MockEvent>) -> Self {
    Self::from_steps(events.into_iter().map(|event| match event {
      MockEvent::Event(event) => MockStep::Input(Ok(event)),
      MockEvent::SleepFor(duration) => MockStep::SleepFor(duration),
      MockEvent::Exit => MockStep::Exit,
    }))
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MockOperation {
  /// Editor operation
  Operation(Operation),

  /// Sleep for a specific amount of time.
  SleepFor(Duration),

  /// End the input stream and discard the remaining steps.
  Exit,
}

pub type MockOperationReader = MockReader<Operation>;

impl MockOperationReader {
  pub fn new(operations: Vec<MockOperation>) -> Self {
    Self::from_steps(operations.into_iter().map(|operation| match operation {
      MockOperation::Operation(operation) => MockStep::Input(operation),
      MockOperation::SleepFor(duration) => MockStep::SleepFor(duration),
      MockOperation::Exit => MockStep::Exit,
    }))
  }
}

enum MockStep<T> {
  Input(T),
  SleepFor(Duration),
  Exit,
}

pub struct MockReader<T> {
  stream: Pin<Box<dyn Stream<Item = T> + Send>>,
}

impl<T: Send + 'static> MockReader<T> {
  fn from_steps(
    steps: impl Iterator<Item = MockStep<T>> + Send + 'static,
  ) -> Self {
    let stream = futures::stream::unfold(steps, |mut steps| async move {
      for step in steps.by_ref() {
        match step {
          MockStep::Input(input) => return Some((input, steps)),
          MockStep::SleepFor(duration) => tokio::time::sleep(duration).await,
          MockStep::Exit => return None,
        }
      }
      None
    })
    .fuse();
    Self {
      stream: Box::pin(stream),
    }
  }
}

impl<T> Stream for MockReader<T> {
  type Item = T;

  fn poll_next(
    mut self: Pin<&mut Self>,
    cx: &mut Context<'_>,
  ) -> Poll<Option<Self::Item>> {
    self.stream.as_mut().poll_next(cx)
  }
}
