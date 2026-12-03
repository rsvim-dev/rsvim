//! Handles that name asynchronous work.
//!
//! The caller is handed an integer: a [`TimerId`] keys the timer table, a
//! [`TaskId`] names one `:Ex` command invocation.

// Timer id, starts from 1.
#[derive(
  Copy, Clone, rsvim_macro::IncrementalId, serde::Serialize, serde::Deserialize,
)]
pub struct TimerId(#[start_from(1)] i32);

// Task id, starts from 1.
#[derive(
  Copy, Clone, rsvim_macro::IncrementalId, serde::Serialize, serde::Deserialize,
)]
pub struct TaskId(#[start_from(1)] usize);
