//! The VIM editor reinvented in Rust+TypeScript.
//!
//! See [rsvim_core] for more details.

use clap::Parser;
use rsvim_core::cli::CliOptions;
use rsvim_core::evloop::Evloop;
use rsvim_core::log;
use rsvim_core::prelude::*;
use std::sync::LazyLock;

static RSVIM_VERSION: LazyLock<String> = LazyLock::new(|| {
  let version_tags =
    include_str!(concat!(env!("OUT_DIR"), "/RSVIM_VERSION.TXT"));

  let version_tags = version_tags
    .split("\n")
    .filter(|line| {
      !line.is_empty() && line.split("=").collect::<Vec<&str>>().len() == 2
    })
    .map(|line| {
      let key_value = line.split("=").collect::<Vec<&str>>();
      let key = key_value[0].trim();
      let value = key_value[1].trim();
      (key.to_string(), value.to_string())
    })
    .collect::<FoldMap<String, String>>();
  let git_commit = match version_tags.get("git_commit") {
    Some(git_commit) => format!("{}, ", git_commit),
    None => "".to_string(),
  };
  let binary_version = format!(
    "{} {} ({}{}, {})",
    env!("CARGO_BIN_NAME"),
    version_tags["version"],
    git_commit,
    version_tags["profile"],
    version_tags["host"]
  );
  let quickjs_version = format!("quickjs {}", version_tags["quickjs"]);
  format!("{}\n{}", binary_version, quickjs_version)
});

fn main() -> IoResult<()> {
  log::init();

  let cli_opts = CliOptions::parse();
  trace!("cli_opts:{:?}", cli_opts);

  if cli_opts.version() {
    println!("{}", *RSVIM_VERSION);
    std::process::exit(0);
  }

  // Explicitly create a tokio runtime for Evloop.
  let rt = tokio::runtime::Runtime::new()?;
  rt.block_on(async {
    // Create event loop.
    let mut evloop = Evloop::new(cli_opts)?;

    // Initialize.
    evloop.init()?;

    // Run loop.
    let exit_code = evloop.run().await?;

    // Shutdown.
    evloop.shutdown()?;

    std::process::exit(exit_code);
  })
}
