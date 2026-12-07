//! Event loop.

pub mod path_cfg;
pub mod ui;
pub mod writer;

#[cfg(test)]
mod path_cfg_tests;

use crate::buf::BufferArc;
use crate::buf::BufferId;
use crate::buf::BufferManager;
use crate::buf::BufferManagerArc;
use crate::chan;
use crate::chan::JsMessage;
use crate::chan::MasterMessage;
use crate::cli::CliOptions;
use crate::cmdltext::CmdlineText;
use crate::cmdltext::CmdlineTextArc;
use crate::evloop::path_cfg::PathConfig;
use crate::hl::ColorSchemeManager;
use crate::hl::ColorSchemeManagerArc;
use crate::js::JsRuntime;
use crate::js::JsRuntimeOptions;
use crate::js::command::CommandManager;
use crate::js::command::CommandManagerArc;
#[cfg(test)]
use crate::js::ops::OpTable;
use crate::js::resource::ResourceTable;
use crate::js::resource::ResourceTableArc;
use crate::js::timers::DueTimer;
use crate::prelude::*;
use crate::state::State;
use crate::state::StateContext;
use crate::state::Stateful;
#[cfg(test)]
use crate::state::ops::Operation;
use crate::state::ops::cmdline_ops;
use crate::syntax;
use crate::syntax::SyntaxEdit;
use crate::syntax::SyntaxEditNew;
use crate::syntax::SyntaxManager;
use crate::syntax::SyntaxManagerArc;
#[cfg(test)]
use crate::tests::evloop::IdleBarrier;
#[cfg(test)]
use crate::tests::evloop::MockEventReader;
#[cfg(test)]
use crate::tests::evloop::MockOperationReader;
#[cfg(test)]
use crate::tests::evloop::WAIT_IDLE_LIMIT;
use crate::ui::canvas::Canvas;
use crate::ui::canvas::CanvasArc;
use crate::ui::tree::*;
use crate::ui::widget::WidgetContext;
use crossterm::event::Event;
use crossterm::event::EventStream;
use futures::Stream;
use futures::StreamExt;
use itertools::Itertools;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use taffy::Style;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::mpsc::unbounded_channel;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use writer::StdoutWritable;
use writer::StdoutWriterValue;

/// The editor's shared data.
///
/// Cloning it is cheap and every clone is the same editor: the fields are
/// `Arc`s, except `cli_opts`, which is plain data. [`Evloop`] owns the loop,
/// while the javascript bindings can only reach the state stored in the
/// context, i.e. [`crate::js::JsState`], through
/// [`get_state`](crate::js::get_state); they have no way to reach the outer
/// `Evloop`. Both hold a clone of this struct.
#[derive(Debug, Clone)]
pub struct Editor {
  /// Command line options.
  pub cli_opts: CliOptions,
  /// Widget tree for UI.
  pub tree: TreeArc,
  /// Vim buffers.
  pub buffer_manager: BufferManagerArc,
  /// Cmdline text.
  pub cmdline_text: CmdlineTextArc,
  /// Syntax and parsers.
  pub syntax_manager: SyntaxManagerArc,
  /// Colorschemes.
  pub colorscheme_manager: ColorSchemeManagerArc,
  /// Vim commands.
  pub command_manager: CommandManagerArc,
  /// Resources.
  pub resource_table: ResourceTableArc,
}

/// The editor's owner: the javascript runtime, and all the shared editor data in
/// one place.
///
/// For slow tasks that are suitable to put in the background, this event loop
/// will spawn them in tokio's async tasks and let them sync back data once
/// they are done. The event loop controls all the tasks with
/// [`CancellationToken`] and [`TaskTracker`].
///
/// The javascript engine is not thread-safe and tokio's tasks are, so the two
/// only exchange plain data over channels; see [`crate::js::ops`].
pub struct Evloop {
  /// Monotonic time when the event loop was constructed.
  pub startup_moment: Instant,
  /// Event loop construction time in milliseconds since the Unix epoch.
  pub startup_unix_epoch: u128,
  /// Filesystem paths: config home/entry, cache home, data home.
  ///
  /// Owned here rather than in a process-wide static so each event loop -- and
  /// each test -- can point it somewhere else.
  pub path_config: PathConfig,

  /// Stdout writer for editor mode TUI.
  pub writer: StdoutWriterValue,
  /// Canvas for UI.
  pub canvas: CanvasArc,

  /// Finite-state machine for editing state.
  pub state: State,
  /// Editor's shared data (buffers, UI tree, managers, resources, cli options).
  ///
  /// The same `Arc`s are also cloned into [`crate::js::JsState`], because the
  /// javascript bindings can only reach the state.
  pub editor: Editor,

  /// Cancellation token to notify the main loop to exit.
  pub cancellation_token: CancellationToken,
  /// Task tracker for spawned tasks, there are two trackers:
  ///
  /// 1. Cancellable/deteched tracker for those tasks that are safe to cancel.
  /// 2. Block tracker are for dangerous tasks, user will have to wait for them complete before
  ///    exit the editor.
  ///
  /// Most write file operations are spawned with block tracker to ensure they will be safely
  /// complete to avoid damage user data files. While for most reading operations and pure CPU
  /// calculations, they will be cancelled when editor exit.
  pub detached_tracker: TaskTracker,
  pub blocked_tracker: TaskTracker,
  pub exit_code: i32,

  /// The JavaScript runtime and the state it owns.
  ///
  /// It is a synchronous object. Nothing in it makes progress on its own: the
  /// loop feeds it the three things that can make javascript run -- an ex
  /// command, the completion of an asynchronous operation, a due timer -- and
  /// every one of them goes through [`JsRuntime::enter`]. See [`crate::js::JsRuntime`].
  pub js: JsRuntime,

  /// Channel-1
  ///
  /// Javascript's `Promise` and `async`/`await` are built on tokio tasks: a
  /// binding starts the work as a task, and the task reports back with plain
  /// data, because the javascript engine is not thread-safe and never leaves
  /// this thread (see `crate::js::ops`).
  ///
  /// Two message channels connect them with the event loop:
  ///
  /// - Channel-1 `master_tx` => `master_rx` on `MasterMessage`: what
  ///   javascript asks of the editor (quit, parse a buffer).
  /// - Channel-2 `jsrt_tx` => `jsrt_rx` on `JsMessage`: what makes javascript
  ///   run later -- an ex command from the state machine, or the completion of
  ///   an operation a script started.
  pub master_tx: UnboundedSender<MasterMessage>,
  pub master_rx: UnboundedReceiver<MasterMessage>,

  /// Channel-2, the single javascript channel.
  ///
  /// The sender is cloned into the FSM (`StateContext`) and into the operation
  /// table of the runtime, so it carries both an `:Ex` command from the editor and
  /// the completion of every asynchronous operation a script started, in the
  /// order they happened.
  pub jsrt_tx: UnboundedSender<JsMessage>,
  pub jsrt_rx: UnboundedReceiver<JsMessage>,

  /// Whether the terminal needs to be repainted. Replaces the old
  /// "redraw after every select iteration" behaviour, which turned a busy
  /// javascript loop into a full repaint per tick.
  pub dirty: bool,
}

/// What [`Evloop::tick_event_loop`] found ready.
enum Ready {
  /// A request javascript made to the editor.
  Master(MasterMessage),
  /// An ex command, or the completion of an asynchronous operation.
  Js(JsMessage),
  /// A timer that came due.
  Timer(DueTimer),
}

/// At most this many events are handled before the loop goes back to waiting
/// on terminal input.
///
/// The limit is not about javascript -- a run of microtasks is never cut -- but
/// about the *loop*: a source that keeps producing events (a 1ms interval whose
/// callback takes longer than 1ms) must not starve the terminal. What is left
/// over is not lost: it stays in the channels and the timer table, which wake
/// the next wait immediately, so nothing can be stranded.
const SETTLE_MAX_EVENTS: usize = 256;

/// ... and at most this long.
const SETTLE_BUDGET: Duration = Duration::from_millis(8);

/// How many terminal events are taken in one go, so that a burst of keys (a
/// paste arrives as one) is applied before the screen is repainted once.
const INPUT_BATCH: usize = 64;

/// The input of [`Evloop`]: terminal events, or the mocked equivalent.
///
/// The terminal is just a stream, and so is the mocked input, except that a
/// mocked input can hold its remaining items until the loop has nothing left
/// to do; that is how a test waits for javascript without guessing how long it
/// takes. The defaults are the terminal's: it never holds.
pub trait EvloopInput: Stream + Unpin {
  /// `Some(deadline)` while the input holds its remaining items until the loop
  /// is idle; the loop must be idle by `deadline`.
  fn idle_deadline(&mut self) -> Option<Instant> {
    None
  }

  /// Lets the remaining items go, once the loop is idle.
  fn release_idle(&mut self) {}
}

impl EvloopInput for EventStream {}

impl Evloop {
  /// Runs every javascript-side event that is ready *right now*, without
  /// waiting, and reports whether it ran any.
  ///
  /// Three sources can make javascript run, and they are polled in this order:
  ///
  /// 1. requests javascript made to the editor (`MasterMessage`);
  /// 2. ex commands and finished operations (`JsMessage`);
  /// 3. timers that are due.
  ///
  /// Running one may produce more (a command arms a timer, a completion queues
  /// an ex command), so the loop goes around until a pass finds nothing, the
  /// editor is asked to quit, or the budget is spent -- see
  /// `SETTLE_MAX_EVENTS`.
  ///
  /// This is what makes an event that was queued *before* the loop started
  /// (the config script asked to quit, or issued a write) get served before the
  /// loop looks at terminal input at all.
  pub fn tick_event_loop(&mut self) -> bool {
    let started = Instant::now();
    let mut worked = false;

    for _ in 0..SETTLE_MAX_EVENTS {
      let Some(ready) = self.pop_ready() else {
        break;
      };
      worked = true;
      self.apply(ready);

      if self.cancellation_token.is_cancelled()
        || started.elapsed() >= SETTLE_BUDGET
      {
        break;
      }
    }

    worked
  }

  /// Takes the next event that needs no waiting.
  fn pop_ready(&mut self) -> Option<Ready> {
    if let Ok(request) = self.master_rx.try_recv() {
      return Some(Ready::Master(request));
    }
    if let Ok(message) = self.jsrt_rx.try_recv() {
      return Some(Ready::Js(message));
    }
    self.js.pop_due_timer().map(Ready::Timer)
  }

  /// Handles one event, and notes whether the editor may have changed.
  fn apply(&mut self, ready: Ready) {
    match ready {
      Ready::Master(request) => {
        self.process_master_message(request);
        // A handled request may have changed `exit_code`, or dispatched a
        // background task whose completion redraws later. Marking dirty is the
        // cheap conservative choice: `render_if_dirty` gates it.
        self.dirty = true;
      }
      Ready::Js(message) => self.process_js_message(message),
      Ready::Timer(timer) => self.js.run_timer(timer),
    }

    // Every way into javascript went through `JsRuntime::enter`, which marks the
    // runtime dirty: javascript may have changed anything.
    self.dirty |= self.js.take_dirty();
  }

  /// Runs one message that was queued for javascript.
  fn process_js_message(&mut self, message: JsMessage) {
    match message {
      JsMessage::ExCommandReq(req) => {
        trace!("Recv ExCommandReq:{:?}", req.payload);
        let parsed = lock!(self.editor.command_manager).parse(&req);
        let failure = match parsed {
          Some(command) => command.run(&mut self.js).map(TheErr::from),
          None => Some(TheErr::CommandNotFound(req.payload)),
        };
        if let Some(err) = failure {
          crate::js::err::report_js_error(&self.editor, err);
        }
      }
      JsMessage::OpDone(completion) => self.js.complete(completion),
    }
  }

  /// Executes javascript source code as ES module, i.e. ECMA standard.
  pub fn execute_module(&mut self, filename: &str, source: Option<&str>) {
    if let Err(e) = self.js.execute_module(filename, source) {
      crate::js::err::report_js_error(&self.editor, e);
    }
    self.dirty |= self.js.take_dirty();
  }
}

impl std::fmt::Debug for Evloop {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Evloop").finish_non_exhaustive()
  }
}

impl Evloop {
  pub fn internal_new(
    terminal_cols: u16,
    terminal_rows: u16,
    cli_opts: CliOptions,
    writer: StdoutWriterValue,
    path_config: PathConfig,
  ) -> IoResult<Self> {
    let startup_moment = Instant::now();
    let startup_unix_epoch = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap()
      .as_millis();

    // Canvas
    let canvas_size = size!(terminal_cols, terminal_rows);
    let canvas = Canvas::new(canvas_size);
    let canvas = Canvas::to_arc(canvas);
    let state = State::default();

    // UI Tree
    let style = Style {
      display: taffy::Display::Grid,
      grid_template_rows: vec![
        taffy::prelude::fr(1_u16),
        taffy::prelude::length(1_u16),
      ],
      size: taffy::Size {
        width: taffy::prelude::length(canvas_size.width()),
        height: taffy::prelude::length(canvas_size.height()),
      },
      ..Default::default()
    };
    let tree = Tree::to_arc(Tree::new(style).unwrap());

    // Buffers
    let syntax_manager =
      SyntaxManager::to_arc(SyntaxManager::new(&path_config));
    let colorscheme_manager =
      ColorSchemeManager::to_arc(ColorSchemeManager::new());
    let buffer_manager = BufferManager::new(
      Arc::downgrade(&syntax_manager),
      Arc::downgrade(&colorscheme_manager),
    );
    let cmdline_text = CmdlineText::to_arc(CmdlineText::new(canvas_size));
    let command_manager = CommandManager::to_arc(CommandManager::default());
    let buffer_manager = BufferManager::to_arc(buffer_manager);
    let resource_table = ResourceTable::to_arc(ResourceTable::new());

    let editor = Editor {
      cli_opts,
      tree,
      buffer_manager,
      cmdline_text,
      syntax_manager,
      colorscheme_manager,
      command_manager,
      resource_table,
    };

    let cancellation_token = CancellationToken::new();
    let detached_tracker = TaskTracker::new();
    let blocked_tracker = TaskTracker::new();

    let (master_tx, master_rx) = unbounded_channel();
    let (jsrt_tx, jsrt_rx) = unbounded_channel();
    let js = JsRuntime::new(
      JsRuntimeOptions::default(),
      master_tx.clone(),
      jsrt_tx.clone(),
      editor.clone(),
      &path_config,
      blocked_tracker.clone(),
      detached_tracker.clone(),
    )?;

    Ok(Self {
      startup_moment,
      startup_unix_epoch,
      path_config,
      writer,
      canvas,
      state,
      editor,
      cancellation_token,
      detached_tracker,
      blocked_tracker,
      exit_code: 0,
      js,
      master_tx,
      master_rx,
      jsrt_tx,
      jsrt_rx,
      dirty: false,
    })
  }

  /// Make new event loop.
  pub fn new(cli_opts: CliOptions) -> IoResult<Self> {
    let (cols, rows) = crossterm::terminal::size()?;
    Self::internal_new(
      cols,
      rows,
      cli_opts,
      StdoutWriterValue::editor(),
      PathConfig::new(),
    )
  }

  #[cfg(test)]
  /// Make new event loop for testing.
  pub fn _new_mock(
    cli_opts: CliOptions,
    terminal_columns: u16,
    terminal_rows: u16,
    path_config: PathConfig,
  ) -> IoResult<Self> {
    Self::internal_new(
      terminal_columns,
      terminal_rows,
      cli_opts,
      StdoutWriterValue::dev_null(),
      path_config,
    )
  }

  /// Initialize the editor
  pub fn init(&mut self) -> IoResult<()> {
    // Initialize user js configs
    self.init_config()?;

    self.writer.init()?;

    // Initialize TUI
    self.init_buffers()?;
    self.init_windows()?;
    self.init_pending_messages();

    // Flush logic UI to terminal, i.e. print UI to stdout
    let context = WidgetContext::new(
      self.editor.syntax_manager.clone(),
      self.editor.colorscheme_manager.clone(),
    );
    lock!(self.editor.tree).draw(self.canvas.clone(), &context);
    self.writer.init_complete(&mut lock!(self.canvas))?;

    Ok(())
  }

  /// Initialize user config file.
  fn init_config(&mut self) -> IoResult<()> {
    let config_entry = self.path_config.config_entry().clone();
    if let Some(config_entry) = config_entry {
      // QuickJS resolves the whole import graph while declaring the module, and
      // `JsRuntime::enter` drains the microtask queue, so there is nothing left to
      // "tick" here. What the config queued (an ex command, a request to quit,
      // a write) is served by the first iteration of the loop, before it looks
      // at any terminal input.
      self.execute_module(&config_entry.to_string_lossy(), None);
    }
    Ok(())
  }

  fn add_pending_syntax_edit(&self, buf: BufferArc) {
    let mut buf = lock!(buf);
    if buf.syntax().is_some() {
      let payload = buf.text().rope().clone();
      let version = buf.editing_version();
      buf
        .syntax_mut()
        .as_mut()
        .unwrap()
        .add_pending_edits(SyntaxEdit::New(SyntaxEditNew { payload, version }));
      chan::send_to_master(
        self.master_tx.clone(),
        MasterMessage::SyntaxEditReq(chan::SyntaxEditReq {
          buffer_id: buf.id(),
        }),
      );
    }
  }

  /// Initialize buffers.
  pub fn init_buffers(&mut self) -> IoResult<()> {
    let canvas_size = lock!(self.canvas).size();

    // Create default buffer from `FILES` arguments from cli, or with an empty buffer.
    let input_files = &self.editor.cli_opts.file();
    if !input_files.is_empty() {
      for input_file in input_files.iter() {
        let maybe_buf_id = lock!(self.editor.buffer_manager)
          .new_file_buffer(canvas_size, input_file);
        match maybe_buf_id {
          Ok(buf_id) => {
            let buf = lock!(self.editor.buffer_manager)
              .get(&buf_id)
              .unwrap()
              .clone();
            self.add_pending_syntax_edit(buf);
            trace!("Created file buffer {:?}:{:?}", input_file, buf_id);
          }
          Err(e) => {
            // Send error message to command-line
            error!("Failed to create file buffer {:?}:{:?}", input_file, e);

            // Append error message to command line message history, wait for
            // print once TUI initialized.
            let mut cmdline_text = lock!(self.editor.cmdline_text);
            cmdline_text
              .message_history_mut()
              .push_overwrite(e.to_string());
          }
        }
      }
    } else {
      let (buf_id, buf) = {
        let mut buffer_manager = lock!(self.editor.buffer_manager);
        let buf_id = buffer_manager.new_empty_buffer(canvas_size);
        let buf = buffer_manager.get(&buf_id).unwrap().clone();
        (buf_id, buf)
      };
      self.add_pending_syntax_edit(buf);
      trace!("Created empty buffer {:?}", buf_id);
    }

    Ok(())
  }

  /// Initialize windows.
  pub fn init_windows(&mut self) -> IoResult<()> {
    // Initialize default window, with default buffer.
    let (cursor_blinking, cursor_hidden, cursor_style) = {
      let canvas = lock!(self.canvas);
      let canvas_cursor = canvas.frame().cursor();
      (
        canvas_cursor.blinking(),
        canvas_cursor.hidden(),
        canvas_cursor.style(),
      )
    };
    let mut tree = lock!(self.editor.tree);
    let (_buf_id, buf) = {
      let buffer_manager = lock!(self.editor.buffer_manager);
      let (buf_id, buf) = buffer_manager.first_key_value().unwrap();
      (*buf_id, buf.clone())
    };
    let buf = Arc::downgrade(&buf);
    let cmdline_text = Arc::downgrade(&self.editor.cmdline_text);

    ui::init_default_window(
      &mut tree,
      buf,
      cmdline_text,
      cursor_blinking,
      cursor_hidden,
      cursor_style,
    );

    Ok(())
  }

  // Since we run user's config script (i.e. `.rsvim/rsvim.js`) before
  // initializing TUI/UI-tree. If user calls the `cmd.echo` API directly
  // in their configs right before the editor TUI initialize, the UI tree is
  // not created, and the "command-line-message" widget inside UI tree does not
  // exist.
  //
  // Thus we will have to store the printed messages in
  // `contents.command_line_message_history` temporarily. If the messages are
  // just too many, old messages will be thrown, only new messages are left.
  //
  // And all messages will be print once the editor TUI is initialized.
  fn init_pending_messages(&mut self) {
    let mut cmdline_text = lock!(self.editor.cmdline_text);
    let mut tree = lock!(self.editor.tree);
    cmdline_ops::cmdline_set_last_pending_message_on_initialize(
      &mut tree,
      &mut cmdline_text,
    );
  }

  /// Shutdown.
  pub fn shutdown(&self) -> IoResult<()> {
    self.writer.shutdown()?;

    Ok(())
  }

  /// Handles one terminal event, and reports whether it may have changed the
  /// editor, i.e. whether the screen needs repainting.
  pub fn process_terminal_event(
    &mut self,
    event: Option<IoResult<Event>>,
  ) -> bool {
    match event {
      Some(Ok(event)) => {
        trace!("Polled terminal event ok: {:?}", event);
        let may_change = event_may_change_state(&event);
        let context = StateContext::new(
          self.editor.tree.clone(),
          self.editor.buffer_manager.clone(),
          self.editor.cmdline_text.clone(),
          self.master_tx.clone(),
          self.jsrt_tx.clone(),
        );

        // Handle by state machine
        let stateful = self.state;
        let next_stateful = stateful.handle(&context, event);
        self.state = next_stateful;
        may_change
      }
      Some(Err(e)) => {
        error!("Polled terminal event error: {:?}", e);
        // self.cancellation_token.cancel();
        false
      }
      None => {
        error!("Terminal event stream is exhausted");
        // self.cancellation_token.cancel();
        false
      }
    }
  }

  #[cfg(test)]
  fn _process_mock_operation(&mut self, operation: Option<Operation>) -> bool {
    let Some(operation) = operation else {
      return false;
    };
    trace!("Polled editor operation: {operation:?}");
    let context = StateContext::new(
      self.editor.tree.clone(),
      self.editor.buffer_manager.clone(),
      self.editor.cmdline_text.clone(),
      self.master_tx.clone(),
      self.jsrt_tx.clone(),
    );
    self.state = self.state.handle_op(&context, operation);
    true
  }

  fn process_master_message(&mut self, message: MasterMessage) {
    match message {
      MasterMessage::ExitReq(req) => {
        trace!("Recv ExitReq:{:?}", req.exit_code);
        self.exit_code = req.exit_code;
        self.cancellation_token.cancel();
      }
      MasterMessage::SyntaxEditReq(req) => {
        self.process_syntax_edit_request(req.buffer_id);
      }
      MasterMessage::SyntaxEditResp(resp) => {
        trace!("Recv SyntaxEditResp:{:?}", resp.buffer_id);
      }
    }
  }

  /// Parses and queries the syntax of `buffer_id`, then reports back.
  ///
  /// Split out of [`Evloop::process_master_message`] so the three remaining
  /// master messages (quit, this, and its completion) read as three lines.
  fn process_syntax_edit_request(&mut self, buffer_id: BufferId) {
    if let Some(buf) = lock!(self.editor.buffer_manager).get(&buffer_id) {
      let mut buf = lock!(buf);

      // Early quit if any below conditions are met:
      // 1. Has no syntax
      // 2. Syntax is parsing
      // 3. Syntax has no pending edits
      let has_no_syntax = buf.syntax().is_none();
      let syntax_is_parsing = buf
        .syntax()
        .as_ref()
        .map(|s| s.is_parsing())
        .unwrap_or(false);
      let syntax_has_pending_edits = buf
        .syntax()
        .as_ref()
        .map(|s| !s.pending_edits_is_empty())
        .unwrap_or(false);
      if has_no_syntax || syntax_is_parsing || !syntax_has_pending_edits {
        return;
      }

      let (pending_edits, syn_id, ts_parser, ts_tree, ts_highlight_query) = {
        let syn = buf.syntax_mut().as_mut().unwrap();
        syn.set_is_parsing(true);
        let syn_id = syn.id();
        let pending_edits = syn.drain_pending_edits(..).collect_vec();
        let ts_parser = syn.treesitter_parser();
        let ts_tree = syn.treesitter_tree().clone();
        let ts_highlight_query = syn.treesitter_highlight_query();
        (
          pending_edits,
          syn_id,
          ts_parser,
          ts_tree,
          ts_highlight_query,
        )
      };

      // release lock on the buffer
      drop(buf);

      let buffer_manager = self.editor.buffer_manager.clone();
      let master_tx = self.master_tx.clone();

      self.detached_tracker.spawn_blocking(move || {
        let (parsed_tree, parsed_editing_version, highlight_capture) =
          syntax::parse_and_query(
            ts_parser,
            ts_tree,
            ts_highlight_query,
            pending_edits,
          );

        // If the buffer and its syntax remains the same
        if let Some(buf) = lock!(buffer_manager).get(&buffer_id) {
          let mut buf = lock!(buf);
          if let Some(syn) = buf.syntax_mut() {
            if syn.id() == syn_id {
              syn.set_treesitter_tree(parsed_tree);
              syn.set_editing_version(parsed_editing_version);
              syn.set_highlight_capture(highlight_capture);
              syn.set_is_parsing(false);
            }

            // If buffer already has more pending editings, trigger next
            // parsing immediately.
            if !syn.pending_edits_is_empty() {
              chan::send_to_master(
                master_tx.clone(),
                MasterMessage::SyntaxEditReq(chan::SyntaxEditReq {
                  buffer_id: buf.id(),
                }),
              );
            }
          }
          // Notify syntax parsing/query is completed
          chan::send_to_master(
            master_tx,
            MasterMessage::SyntaxEditResp(chan::SyntaxEditResp {
              buffer_id: buf.id(),
            }),
          );
        }
      });
    }
  }

  /// Stops accepting background work and waits for the part of it that cannot
  /// be abandoned.
  ///
  /// `detached_tracker` holds work whose result nobody would see anyway once
  /// the loop is gone (parser loading, colorscheme parsing, read-only fs
  /// calls), so it is only closed. `blocked_tracker` holds work whose result
  /// was promised to the user -- a write, a child-process wait -- and dropping
  /// it silently is exactly the bug this stage is about, so we wait.
  ///
  /// Every way out of the loop -- input EOF, cancellation, the javascript channel
  /// closing -- funnels through `Evloop::run_inner`, which calls this once.
  pub async fn close_trackers(&mut self) {
    self.detached_tracker.close();
    self.blocked_tracker.close();
    self.blocked_tracker.wait().await;
  }

  /// Repaints the terminal, but only if something actually changed.
  ///
  /// The loop used to draw and write on every iteration, which meant a busy
  /// javascript tick turned into a full repaint per tick.
  pub fn render_if_dirty(&mut self) -> IoResult<()> {
    if !self.dirty {
      return Ok(());
    }
    self.dirty = false;
    self.render()
  }

  fn render(&mut self) -> IoResult<()> {
    let context = WidgetContext::new(
      self.editor.syntax_manager.clone(),
      self.editor.colorscheme_manager.clone(),
    );
    lock!(self.editor.tree).draw(self.canvas.clone(), &context);
    self.writer.write(&mut lock!(self.canvas))
  }

  /// Running the loop, it repeatedly do following steps:
  ///
  /// 1. Receives several things:
  ///    1. User keyboard/mouse events.
  ///    2. Received messages.
  ///    3. Cancellation request (which tells this event loop to quit).
  /// 2. Use the editing state (FSM) to handle the event.
  /// 3. Render the terminal, if anything changed.
  pub async fn run(&mut self) -> IoResult<i32> {
    self
      .run_inner(EventStream::new(), Evloop::process_terminal_event)
      .await
  }

  #[cfg(test)]
  pub async fn _run_mock_events(
    &mut self,
    reader: MockEventReader,
  ) -> IoResult<i32> {
    self.run_inner(reader, Evloop::process_terminal_event).await
  }

  #[cfg(test)]
  pub async fn _run_mock_operations(
    &mut self,
    reader: MockOperationReader,
  ) -> IoResult<i32> {
    self
      .run_inner(reader, Evloop::_process_mock_operation)
      .await
  }

  /// Whether the editor has nothing left to do: no request or message is
  /// queued, and nothing is in the background, see [`_background_is_idle`].
  ///
  /// When it is not idle, something is bound to wake the loop: a queued
  /// message is ready now, an operation in flight reports its completion on
  /// `jsrt_tx`, an armed timer comes due, and a syntax parse reports back on
  /// `master_tx` (asking for another parse if edits arrived meanwhile). That is
  /// what lets a test wait for idle exactly, instead of sleeping for a guessed
  /// duration.
  #[cfg(test)]
  pub fn _is_idle(&self) -> bool {
    self.master_rx.is_empty()
      && self.jsrt_rx.is_empty()
      && _background_is_idle(self.js.ops(), &self.editor.buffer_manager)
  }

  /// The single event loop.
  ///
  /// The entry points provide an input stream and the handler for its items.
  /// The terminal and the mocked input both run here, so the tests exercise
  /// the loop the editor runs.
  async fn run_inner<S, H>(&mut self, mut io: S, on_input: H) -> IoResult<i32>
  where
    S: EvloopInput,
    H: Fn(&mut Evloop, Option<S::Item>) -> bool,
  {
    // The first frame is not drawn here: `init()` already did
    // `lock!(tree).draw(...)` + `writer.init_complete(...)`; drawing again
    // would flash two frames on startup.
    loop {
      // Only a mocked input ever holds, see `EvloopInput::idle_deadline`.
      #[cfg(test)]
      if let Some(deadline) = io.idle_deadline() {
        if self
          ._tick_until_idle(&mut io, &on_input, deadline)
          .await?
          .is_break()
        {
          break;
        }
        continue;
      }

      if self.tick(&mut io, &on_input).await?.is_break() {
        break;
      }
    }

    // Input EOF, cancellation and a closed javascript channel all wait for
    // in-flight writes before the editor exits.
    self.close_trackers().await;

    Ok(self.exit_code)
  }

  /// One iteration of `Evloop::run_inner` while the input holds its remaining
  /// items: releases them if the loop is idle, and otherwise waits for one
  /// event with [`Evloop::tick`].
  ///
  /// `tick` settles what is ready before it waits, and that can be the last
  /// thing there was to do: the held input would then never wake the wait. So
  /// the tick gets an [`IdleBarrier`] for its input instead, which ends the tick
  /// once nothing is left that could wake it, and the next iteration checks
  /// again.
  #[cfg(test)]
  async fn _tick_until_idle<S, H>(
    &mut self,
    io: &mut S,
    on_input: &H,
    deadline: Instant,
  ) -> IoResult<ControlFlow<()>>
  where
    S: EvloopInput,
    H: Fn(&mut Evloop, Option<S::Item>) -> bool,
  {
    if self._is_idle() {
      io.release_idle();
      return Ok(ControlFlow::Continue(()));
    }

    let ops = self.js.ops().clone();
    let buffer_manager = self.editor.buffer_manager.clone();
    let background_idle = move || _background_is_idle(&ops, &buffer_manager);
    let mut barrier = IdleBarrier::new(&background_idle);
    let tick = self.tick(&mut barrier, on_input);
    let flow = match tokio::time::timeout_at(deadline, tick).await {
      Ok(flow) => flow?,
      Err(_) => panic!(
        "the event loop is not idle after {:?}: {} operation(s) in flight, {} timer(s) armed, {} buffer(s) parsing syntax",
        WAIT_IDLE_LIMIT,
        self.js.ops().pending_len(),
        self.js.ops().timers_len(),
        _syntax_pending_len(&self.editor.buffer_manager),
      ),
    };

    // The barrier ending is not the input ending: check again.
    if barrier.reached() && !self.cancellation_token.is_cancelled() {
      return Ok(ControlFlow::Continue(()));
    }
    Ok(flow)
  }

  /// One iteration of `Evloop::run_inner`: **the** top-level loop body.
  ///
  /// The loop is event-driven, and javascript is just one of the things that
  /// produce events. One iteration is:
  ///
  /// 1. **Settle.** Handle everything javascript-side that is ready right now
  ///    ([`Evloop::tick_event_loop`]): requests javascript made to the editor, ex
  ///    commands, finished operations, due timers. Bounded, so a source that
  ///    never runs dry cannot starve the terminal. This comes first so that
  ///    what was queued before the loop began -- the config script asked to
  ///    quit, or issued a write -- is served before any terminal input is
  ///    looked at.
  /// 2. **Paint** if anything changed, because the next step can block for as
  ///    long as the user likes.
  /// 3. **Wait for one event** from any source, and handle it. If it was
  ///    terminal input, take the rest of the burst that is already waiting, so
  ///    a run of keys is applied before the screen is repainted once.
  ///    Input EOF ends the loop.
  ///
  /// There is no step that drives javascript. Javascript never makes progress
  /// on its own: it runs when an event above hands it something, through
  /// [`JsRuntime::enter`], which also drains the microtask queue and reports
  /// unhandled rejections. That is why nothing here polls an engine scheduler
  /// or needs a wake-up bridge, and why every callback the user wrote is
  /// followed by exactly one chance to repaint.
  ///
  /// Split out of the `loop` so tests can drive the loop one iteration at a
  /// time instead of racing against a real input stream. Production calls it
  /// only from `Evloop::run_inner`, so the split changes no behaviour: for the
  /// terminal, `run_inner` is exactly
  /// `loop { if tick(..).is_break() { break } }`.
  pub async fn tick<S, H>(
    &mut self,
    io: &mut S,
    on_input: &H,
  ) -> IoResult<ControlFlow<()>>
  where
    S: Stream + Unpin,
    H: Fn(&mut Evloop, Option<S::Item>) -> bool,
  {
    // ---- 1. settle ----
    self.tick_event_loop();
    if self.cancellation_token.is_cancelled() {
      return Ok(ControlFlow::Break(()));
    }

    // ---- 2. paint before blocking ----
    self.render_if_dirty()?;

    // ---- 3. wait for one event ----
    let mut flow = ControlFlow::Continue(());

    tokio::select! {

      // [A] An ex command or a finished operation.
      msg = self.jsrt_rx.recv() => {
        match msg {
          Some(message) => self.apply(Ready::Js(message)),
          // Every sender is gone, so no javascript result can ever arrive.
          // This must not happen on the normal exit path (`jsrt_tx` is owned by
          // `Evloop`), so bail out instead of hanging silently.
          None => flow = ControlFlow::Break(()),
        }
      }

      // [B] A javascript-initiated request to the editor.
      req = self.master_rx.recv() => {
        if let Some(req) = req {
          self.apply(Ready::Master(req));
        }
      }

      // [C] Terminal input, or the mocked equivalent.
      item = io.next() => {
        flow = self.handle_input(item, on_input);
        if flow.is_continue() {
          flow = self.drain_input(io, on_input).await;
        }
      }

      // [D] Cancellation.
      _ = self.cancellation_token.cancelled() => {
        flow = ControlFlow::Break(());
      }

      // [E] A timer came due. `Ready(None)` -- no timer is armed -- disables
      // the branch for this wait instead of spinning on it.
      Some(timer) = std::future::poll_fn(|cx| self.js.poll_timer(cx)) => {
        self.apply(Ready::Timer(timer));
      }
    }

    // Leaving the loop: put the final state on screen. Otherwise the repaint
    // belongs to the next iteration, after it has settled whatever this event
    // queued (an ex command), so that one event costs one frame.
    if flow.is_break() {
      self.render_if_dirty()?;
    }

    Ok(flow)
  }

  /// Handles one terminal event.
  fn handle_input<T, H>(
    &mut self,
    item: Option<T>,
    on_input: &H,
  ) -> ControlFlow<()>
  where
    H: Fn(&mut Evloop, Option<T>) -> bool,
  {
    if item.is_none() {
      return ControlFlow::Break(());
    }
    if on_input(self, item) {
      self.dirty = true;
    }
    ControlFlow::Continue(())
  }

  /// Takes the terminal events that are already waiting, without waiting for
  /// more, up to `INPUT_BATCH`.
  ///
  /// The stream is polled with the loop's *own* waker, never with a throwaway
  /// one (`now_or_never()` polls with a no-op waker). That matters because
  /// crossterm's `EventStream` remembers the waker of the poll that found
  /// nothing, wakes only that one when input arrives, and does not register
  /// another while one is pending. Polling it with a no-op waker therefore
  /// parks the stream behind a waker nobody listens to: the first key is
  /// handled, and every later key waits until something else wakes the loop.
  /// A mocked stream cannot show this; only a real terminal does.
  async fn drain_input<S, H>(
    &mut self,
    io: &mut S,
    on_input: &H,
  ) -> ControlFlow<()>
  where
    S: Stream + Unpin,
    H: Fn(&mut Evloop, Option<S::Item>) -> bool,
  {
    for _ in 0..INPUT_BATCH {
      // `poll!` polls with the waker of the task that is running.
      let std::task::Poll::Ready(item) = futures::poll!(io.next()) else {
        break;
      };
      if self.handle_input(item, on_input).is_break() {
        return ControlFlow::Break(());
      }
    }
    ControlFlow::Continue(())
  }
}

/// Whether a terminal event can change what is on screen.
///
/// The state machines ignore mouse and focus events, but crossterm's
/// `EnableMouseCapture` asks the terminal to report *every* mouse movement
/// (`?1003h`), so treating each event as a reason to repaint would repaint on
/// every twitch of the mouse. Update this when the state machines start
/// handling them.
fn event_may_change_state(event: &Event) -> bool {
  !matches!(
    event,
    Event::Mouse(_) | Event::FocusGained | Event::FocusLost
  )
}

/// Whether nothing is left in the background that could make the loop run
/// again: no javascript operation is in flight, no timer is armed, and no
/// buffer's syntax is being parsed or has edits waiting to be parsed.
#[cfg(test)]
fn _background_is_idle(
  ops: &OpTable,
  buffer_manager: &BufferManagerArc,
) -> bool {
  ops.pending_len() == 0
    && ops.timers_len() == 0
    && _syntax_pending_len(buffer_manager) == 0
}

/// How many buffers have a syntax parse running or edits waiting for one.
#[cfg(test)]
fn _syntax_pending_len(buffer_manager: &BufferManagerArc) -> usize {
  lock!(buffer_manager)
    .values()
    .filter(|buf| {
      lock!(buf)
        .syntax()
        .as_ref()
        .is_some_and(|syn| syn.is_parsing() || !syn.pending_edits_is_empty())
    })
    .count()
}
