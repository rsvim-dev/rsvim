//! Internal tree structure.

pub mod context;
pub mod inode;
pub mod itree;
pub mod shapes;
pub use context::*;
pub use inode::*;
pub use itree::*;

#[cfg(test)]
mod context_tests;
#[cfg(test)]
mod inode_tests;
#[cfg(test)]
mod itree_tests;
#[cfg(test)]
mod shapes_tests;
