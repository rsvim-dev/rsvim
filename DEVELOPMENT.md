# Development

## Toolchain

Please setup your development environment with:

- Latest C++ toolchain:
  - For Linux, install [gcc](https://gcc.gnu.org/).
  - For macOS, install [Xcode Clang](https://developer.apple.com/xcode/).
  - For Windows, install [Visual Studio with C++/C# Desktop Components](https://visualstudio.microsoft.com/), [LLVM](https://llvm.org/).
- Install [mise](https://github.com/jdx/mise), then run `mise i` and `npm i`. This installs all cli tools and npm packages.

## Repository

Sync git submodules with below commands:

- Run `git submodule update --init --recursive` to update all the recursive submodules.
- Run `git submodule update --remote --merge` to update to latest commit.

Optionally clone related repositories alongside `rsvim` (from the same parent directory):

- To contribute to the [RSVIM documentation website](https://rsvim.pages.dev/), run `git clone https://github.com/rsvim-dev/rsvim-pages`.
- To contribute to RSVIM assets, run `git clone https://github.com/rsvim-dev/assets`.
- To contribute to RSVIM RFCs, run `git clone https://github.com/rsvim-dev/rfc`.

## Commands

All development commands are defined in the [justfile](./justfile). Run `just`
to list the recipes, and `just --usage RECIPE` to see a recipe's parameters.
Extra arguments are forwarded to the underlying tool, for example
`just build --release` or `just test buf`.

| Command            | Description                                                        |
| ------------------ | ------------------------------------------------------------------ |
| `just build`       | `cargo build`, extra arguments are forwarded.                      |
| `just build-msrv`  | `cargo +1.95 build`, builds with the minimum supported Rust.       |
| `just clippy`      | `cargo clippy --workspace --all-targets`.                          |
| `just clippy-msrv` | `cargo +1.95 clippy --workspace --all-targets`.                    |
| `just test`        | `cargo nextest run`, runs all tests when no filter is given.       |
| `just test-msrv`   | `cargo +1.95 nextest run`.                                         |
| `just test-list`   | `cargo nextest list`, lists tests without running them.            |
| `just miri`        | `cargo +nightly miri nextest run` for `rsvim_core`.                |
| `just bench NAME`  | `cargo bench -p rsvim_core --bench NAME`.                          |
| `just typos`       | Check spelling with `typos`.                                       |
| `just fmt`         | Format TOML, Markdown, TypeScript and Rust.                        |
| `just fmt-check`   | Same as `fmt`, but only check and exit non-zero on differences.    |
| `just bundle`      | Compile TypeScript to JavaScript and bundle the runtime.           |
| `just doc-check`   | `cargo doc --workspace`, builds the documentation.                 |
| `just doc`         | Builds rustdoc, then serves `target/doc` with browser-sync.        |
| `just release`     | `cargo release`, publishes `rsvim_macro` then the other crates.    |
| `just npmpack`     | Bump the npm package version in `package.json`.                    |
| `just ci`          | Run the CI checks locally: bundle, fmt-check, typos, clippy, test. |

A few tips:

- `RSVIM_LOG` defaults to `trace`; override it with `RSVIM_LOG=debug just test`.
- To debug the binary, run `RUST_BACKTRACE=full RSVIM_LOG=trace ./target/debug/rsvim`. It writes all the
  logs to a file named `rsvim_YYYY-MM-DD_HH-mm-ss-SSS.log`.

## Principles

- Always use English everywhere: code and comments, documentation, commit
  messages, pull requests and issues.

### Rust

- Always name Rust modules `xxx.rs`, rather than `xxx/mod.rs`. Always keep the unit tests for `xxx.rs` in `xxx_tests.rs`, in the same directory.
- Never import through `super` (`use super::xxx;` / `pub use super::xxx;`) outside unit test files (`xxx_tests.rs`). Never use `pub(...)` such as `pub(super)`, `pub(crate)`, etc, just `pub`.
- After the file's leading comments, there are two sections, separated with one blank line. The first section contains module declarations (`pub mod xxx;` / `mod xxx;`) and imports (`pub use xxx;` / `use xxx;`). The second section contains test module declarations (`#[cfg(test)] mod xxx_tests;`). Within each section, there should be no blank lines.
