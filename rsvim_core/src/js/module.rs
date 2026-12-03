//! Module path and source types shared by the loader and the error type.
//!
//! QuickJS does the graph walk itself, so these are the only two things the
//! rest of the crate still has to name: a resolved module identity and the
//! source text handed back to the engine.
//!
//! The loaders live in the submodules: [`core_loader`] holds the sources baked
//! into the binary and hands them to the engine, [`fs_loader`] does the same for
//! files on disk.

pub mod core_loader;
pub mod fs_loader;
pub use core_loader::CORE_MODULES;
pub use core_loader::CoreLoader;
pub use core_loader::CoreResolver;
pub use fs_loader::FsLoader;
pub use fs_loader::FsResolver;

#[cfg(test)]
mod core_loader_tests;
#[cfg(test)]
mod fs_loader_tests;

/// The identity of a loaded module.
pub type ModulePath = String;

/// The source text of a loaded module.
pub type ModuleSource = String;
