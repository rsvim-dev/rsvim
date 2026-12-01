// use crate::cfg::path_cfg::PathConfig;
use crate::cli::CliOptions;
use crate::evloop::Rsvim;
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
use std::time::Duration;

#[derive(Debug)]
pub struct TempConfigDir {
  pub home_dir: assert_fs::TempDir,
  pub xdg_config_home: assert_fs::TempDir,
  pub xdg_cache_home: assert_fs::TempDir,
  pub xdg_data_home: assert_fs::TempDir,
}

#[derive(Debug, Clone)]
pub struct TempPathConfig {
  pub home_dir: PathBuf,
  pub xdg_config_home: PathBuf,
  pub xdg_cache_home: PathBuf,
  pub xdg_data_home: PathBuf,
}

thread_local! {
  pub static TEMP_PATH_CONFIG: RefCell<Option<TempPathConfig>> = const { RefCell::new(None) };
}

impl TempConfigDir {
  pub fn create() -> Self {
    let temp_dirs = TempConfigDir {
      home_dir: assert_fs::TempDir::new().unwrap(),
      xdg_config_home: assert_fs::TempDir::new().unwrap(),
      xdg_cache_home: assert_fs::TempDir::new().unwrap(),
      xdg_data_home: assert_fs::TempDir::new().unwrap(),
    };

    let temp_path = TempPathConfig {
      home_dir: temp_dirs.home_dir.to_path_buf(),
      xdg_config_home: temp_dirs.xdg_config_home.to_path_buf(),
      xdg_cache_home: temp_dirs.xdg_cache_home.to_path_buf(),
      xdg_data_home: temp_dirs.xdg_data_home.to_path_buf(),
    };

    TEMP_PATH_CONFIG.with_borrow_mut(|p| *p = Some(temp_path));

    temp_dirs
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
) -> Rsvim {
  Rsvim::mock_new(terminal_cols, terminal_rows, cli_opts).unwrap()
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
