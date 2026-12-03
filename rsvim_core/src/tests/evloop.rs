use crate::cli::CliOptions;
use crate::evloop::Evloop;
use crate::evloop::path_cfg::PathConfig;
use crate::prelude::*;
use crate::state::ops::Operation;
use assert_fs::TempDir;
use assert_fs::prelude::*;
use crossterm::event::Event;
use futures::Stream;
use futures::StreamExt;
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;

// A test's filesystem is one temporary root; each base directory a
// [`PathConfig`] is built from is a sub-directory of it.
const HOME_DIR: &str = "home";
const XDG_CONFIG_HOME: &str = "xdg_config_home";
const XDG_CACHE_HOME: &str = "xdg_cache_home";
const XDG_DATA_HOME: &str = "xdg_data_home";

/// Writes `sources` into `$XDG_CONFIG_HOME/rsvim/` of a new temporary root,
/// and returns the root.
///
/// The root is deleted when dropped, so keep it alive for the whole test.
pub fn make_configs(sources: Vec<(&Path, &str)>) -> TempDir {
  let root = TempDir::new().unwrap();

  for (path, src) in sources.iter() {
    let path = root.child(XDG_CONFIG_HOME).child("rsvim").child(path);
    path.touch().unwrap();
    std::fs::write(path, src).unwrap();
  }

  root
}

/// Writes `sources` into `$HOME/` of a new temporary root, and returns the
/// root.
///
/// The root is deleted when dropped, so keep it alive for the whole test.
pub fn make_home_configs(sources: Vec<(&Path, &str)>) -> TempDir {
  let root = TempDir::new().unwrap();

  for (path, src) in sources.iter() {
    let path = root.child(HOME_DIR).child(path);
    path.touch().unwrap();
    std::fs::write(path, src).unwrap();
  }

  root
}

/// Builds the mock path config of a temporary root.
///
/// Which config home/entry wins depends on which `rsvim.js` files exist, so
/// build it after the config files are written.
pub fn make_path_config(root: &Path) -> PathConfig {
  PathConfig::from_dirs(
    root.join(XDG_CONFIG_HOME),
    root.join(HOME_DIR),
    root.join(XDG_CACHE_HOME),
    root.join(XDG_DATA_HOME),
  )
}

/// Makes an event loop whose path config is mocked by the temporary `root`,
/// see [`make_configs`] and [`make_home_configs`].
pub fn make_event_loop(
  terminal_cols: u16,
  terminal_rows: u16,
  cli_opts: CliOptions,
  root: &Path,
) -> Evloop {
  let path_config = make_path_config(root);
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
