use crate::cli::CliOptions;
use crate::evloop::Evloop;
use crate::evloop::EvloopInput;
use crate::evloop::path_cfg::PathConfig;
use crate::prelude::*;
use crate::state::ops::Operation;
use crate::tests::tmp::TempDir;
use assert_fs::prelude::*;
use crossterm::event::Event;
use futures::Stream;
use std::collections::VecDeque;
use std::marker::PhantomData;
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
  Evloop::_new_mock(cli_opts, terminal_cols, terminal_rows, path_config)
    .unwrap()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MockEvent {
  /// Normal keyboard event
  Event(Event),

  /// Hold the remaining steps until the event loop is idle, see
  /// [`Evloop::_is_idle`](crate::evloop::Evloop::_is_idle).
  WaitIdle,

  /// End the input stream and discard the remaining steps.
  Exit,
}

pub type MockEventReader = MockReader<IoResult<Event>>;

impl MockEventReader {
  pub fn new(events: Vec<MockEvent>) -> Self {
    Self::from_steps(events.into_iter().map(|event| match event {
      MockEvent::Event(event) => MockStep::Input(Ok(event)),
      MockEvent::WaitIdle => MockStep::WaitIdle,
      MockEvent::Exit => MockStep::Exit,
    }))
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MockOperation {
  /// Editor operation
  Operation(Operation),

  /// Hold the remaining steps until the event loop is idle, see
  /// [`Evloop::_is_idle`](crate::evloop::Evloop::_is_idle).
  WaitIdle,

  /// End the input stream and discard the remaining steps.
  Exit,
}

pub type MockOperationReader = MockReader<Operation>;

impl MockOperationReader {
  pub fn new(operations: Vec<MockOperation>) -> Self {
    Self::from_steps(operations.into_iter().map(|operation| match operation {
      MockOperation::Operation(operation) => MockStep::Input(operation),
      MockOperation::WaitIdle => MockStep::WaitIdle,
      MockOperation::Exit => MockStep::Exit,
    }))
  }
}

enum MockStep<T> {
  Input(T),
  WaitIdle,
  Exit,
}

/// The mocked input stream: yields the inputs of its steps in order.
///
/// A `WaitIdle` step makes the stream pending until the loop releases it with
/// [`EvloopInput::release_idle`]. The stream cannot see the event loop, so it
/// is `Evloop::run_inner` that decides when the loop is idle, and it does not
/// poll this stream meanwhile (see [`IdleBarrier`]).
pub struct MockReader<T> {
  steps: VecDeque<MockStep<T>>,
  /// When the `WaitIdle` step the stream is holding at must be released by.
  idle_deadline: Option<Instant>,
}

impl<T> MockReader<T> {
  fn from_steps(steps: impl Iterator<Item = MockStep<T>>) -> Self {
    Self {
      steps: steps.collect(),
      idle_deadline: None,
    }
  }

  /// Whether the stream is holding at a `WaitIdle` step.
  fn is_waiting_idle(&self) -> bool {
    matches!(self.steps.front(), Some(MockStep::WaitIdle))
  }
}

/// How long a `WaitIdle` step may hold before the loop fails the test, instead
/// of hanging it.
pub const WAIT_IDLE_LIMIT: Duration = Duration::from_secs(30);

impl<T: Unpin> EvloopInput for MockReader<T> {
  fn idle_deadline(&mut self) -> Option<Instant> {
    if !self.is_waiting_idle() {
      return None;
    }
    Some(
      *self
        .idle_deadline
        .get_or_insert_with(|| Instant::now() + WAIT_IDLE_LIMIT),
    )
  }

  fn release_idle(&mut self) {
    if self.is_waiting_idle() {
      self.steps.pop_front();
      self.idle_deadline = None;
    }
  }
}

impl<T: Unpin> Stream for MockReader<T> {
  type Item = T;

  fn poll_next(
    self: Pin<&mut Self>,
    _cx: &mut Context<'_>,
  ) -> Poll<Option<Self::Item>> {
    let this = self.get_mut();
    match this.steps.front() {
      None => Poll::Ready(None),
      Some(MockStep::Exit) => {
        this.steps.clear();
        Poll::Ready(None)
      }
      Some(MockStep::Input(_)) => match this.steps.pop_front() {
        Some(MockStep::Input(input)) => Poll::Ready(Some(input)),
        _ => unreachable!(),
      },
      Some(MockStep::WaitIdle) => Poll::Pending,
    }
  }
}

/// What `Evloop::run_inner` gives `tick` as its input while the mocked input
/// is held at a `WaitIdle` step.
///
/// `tick` settles everything that is ready before it waits, and that can be
/// the last thing the loop had to do; waiting on the held input would then
/// never end. The wait polls this stream after the settle, and it asks
/// `background_idle` each time: once nothing is left that could wake the
/// loop, it ends, which ends the tick and lets the caller check again.
pub struct IdleBarrier<'a, T> {
  background_idle: &'a dyn Fn() -> bool,
  reached: bool,
  _item: PhantomData<fn() -> T>,
}

impl<'a, T> IdleBarrier<'a, T> {
  pub fn new(background_idle: &'a dyn Fn() -> bool) -> Self {
    Self {
      background_idle,
      reached: false,
      _item: PhantomData,
    }
  }

  /// Whether the stream ended because nothing was left in the background.
  pub fn reached(&self) -> bool {
    self.reached
  }
}

impl<T> Stream for IdleBarrier<'_, T> {
  type Item = T;

  fn poll_next(
    self: Pin<&mut Self>,
    _cx: &mut Context<'_>,
  ) -> Poll<Option<Self::Item>> {
    let this = self.get_mut();
    if (this.background_idle)() {
      this.reached = true;
      Poll::Ready(None)
    } else {
      // Whatever is left wakes the wait by itself.
      Poll::Pending
    }
  }
}
