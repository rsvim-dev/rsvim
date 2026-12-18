<p align="center">
  <img alt="RSVIM logo" src="https://raw.githubusercontent.com/rsvim-dev/assets/main/logo/RSVIM-logo.svg" />
</p>

<p align="center">
The Vim editor reinvented in Rust+JavaScript.
</p>

<p align="center">
  <a href="https://crates.io/crates/rsvim"><img alt="crates" src="https://img.shields.io/crates/v/rsvim" /></a>
  <a href="https://www.npmjs.com/package/rsvim-types"><img alt="npmjs" src="https://img.shields.io/npm/v/rsvim-types" /></a>
  <a href="https://docs.rs/rsvim_core/latest/"><img alt="rustdocs" src="https://img.shields.io/docsrs/rsvim_core?label=docs.rs" /></a>
  <!-- a href="https://github.com/rsvim-dev/rsvim/actions/workflows/release.yml"><img alt="release.yml" src="https://img.shields.io/github/actions/workflow/status/rsvim-dev/rsvim/release.yml" /></a-->
  <a href="https://github.com/rsvim-dev/rsvim/actions/workflows/ci.yml"><img alt="ci.yml" src="https://img.shields.io/github/actions/workflow/status/rsvim-dev/rsvim/ci.yml?branch=main&label=ci" /></a>
  <a href="https://app.codecov.io/gh/rsvim-dev/rsvim"><img alt="codecov" src="https://img.shields.io/codecov/c/github/rsvim-dev/rsvim" /></a>
  <a href="https://discord.gg/5KtRUCAByB"><img alt="discord" src="https://img.shields.io/discord/1220171472329379870?logo=discord&style=social&label=discord" /></a>
</p>

> [!CAUTION]
>
> _**RSVIM is in an early stage of development and is not ready for daily use. Use [Neovim](https://neovim.io/) or [Vim](https://www.vim.org/) instead.**_

## About

RSVIM is an open-source terminal text editor built from scratch with [Rust](https://www.rust-lang.org/), [Tokio](https://tokio.rs/), and the [QuickJS](https://github.com/quickjs-ng/quickjs/) JavaScript engine. It follows the main features, concepts, and philosophy of [Neovim](https://neovim.io/) and [Vim](https://www.vim.org/), and aims to be:

- A fast editor that uses all CPU cores and never freezes.
- A powerful TUI engine that provides widgets, event handlers, layouts, and more.
- An editing service that lets multiple users work together remotely.
- A text processing tool that integrates with the shell environment.

## Installation

Download prebuilt executables from the [Releases](https://github.com/rsvim-dev/rsvim/releases) page.

To build with cargo, you need Rust 1.95.0 or later:

```bash
cargo install rsvim
```

To build from the latest source:

```bash
git clone https://github.com/rsvim-dev/rsvim.git
cd rsvim
cargo install --path ./rsvim_cli
```

## Get Started

Start RSVIM with `rsvim`, or edit a file with `rsvim path/to/file`. See the [documentation](https://rsvim.pages.dev/) for more details.

## Contributing

Contributions are welcome. Read [DEVELOPMENT.md](./DEVELOPMENT.md) to set up the development environment and run development commands.

The roadmap and high-level design live in the [RFC repository](https://github.com/rsvim-dev/rfc). Submit ideas and design proposals there when they require substantial effort.

## Credits

The initial JavaScript runtime and [Minimum Common Web Platform API](https://min-common-api.proposal.wintertc.org/) implementation use the following projects as references:

- **[dune](https://github.com/aalykiot/dune)**: A hobby runtime for JavaScript and TypeScript 🚀.
- **[deno](https://github.com/denoland/deno)**: A modern runtime for JavaScript and TypeScript.

## Supporting the Project

If you find RSVIM useful, consider sponsoring the project. Sponsorship supports contributors and maintenance efforts.

- [GitHub Sponsors](https://github.com/sponsors/rsvim)
- [Open Collective](https://opencollective.com/rsvim)

## License

Licensed under the [Vim License](./LICENSE.txt).
