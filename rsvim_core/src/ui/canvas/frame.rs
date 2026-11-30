//! Frame inside the canvas.

pub mod cell;
pub mod cursor;
use crate::prelude::*;
use crate::ui::canvas::internal::iframe::Iframe;
use cell::Cell;
use cursor::Cursor;
use roaring::RoaringBitmap;
use std::ops::Range;

#[cfg(test)]
use compact_str::CompactString;

#[cfg(test)]
mod cell_tests;
#[cfg(test)]
mod cursor_tests;

#[derive(Debug, Clone)]
/// Logical frame for the canvas.
///
/// When UI widget tree drawing on the canvas, it actually draws on the current frame. Then the
/// canvas will diff the changes made by UI tree, and only print the changes to hardware device.
pub struct Frame {
  /// Iframe
  iframe: Iframe,
  /// Cursor
  cursor: Cursor,
}

impl Frame {
  /// Make new frame.
  pub fn new(size: U16Size, cursor: Cursor) -> Self {
    Frame {
      iframe: Iframe::new(size),
      cursor,
    }
  }

  // Utils {

  /// Convert start position and length of following N elements into Vec range.
  ///
  /// Returns the left-inclusive right-exclusive index range.
  pub fn pos2range(&self, pos: U16Pos, n: usize) -> Range<usize> {
    self.iframe.pos2range(pos, n)
  }

  /// Convert start index and length of following N elements into Vec range.
  pub fn idx2range(&self, index: usize, n: usize) -> Range<usize> {
    self.iframe.idx2range(index, n)
  }

  /// Convert (position) X and Y into Vec index.
  pub fn xy2idx(&self, x: usize, y: usize) -> usize {
    self.iframe.xy2idx(x, y)
  }

  /// Convert position into Vec index.
  pub fn pos2idx(&self, pos: U16Pos) -> usize {
    self.iframe.pos2idx(pos)
  }

  /// Convert index into (position) X and Y.
  ///
  /// Returns `(x, y)`.
  ///
  /// # Panics
  ///
  /// If index is outside of frame shape.
  pub fn idx2xy(&self, index: usize) -> (usize, usize) {
    self.iframe.idx2xy(index)
  }

  /// Convert index into position.
  ///
  /// # Panics
  ///
  /// If index is outside of frame shape.
  pub fn idx2pos(&self, index: usize) -> U16Pos {
    let (x, y) = self.idx2xy(index);
    point!(x as u16, y as u16)
  }

  // Utils }

  /// Get current frame size.
  pub fn size(&self) -> U16Size {
    self.iframe.size()
  }

  /// Whether the frame is zero sized.
  pub fn is_zero_sized(&self) -> bool {
    self.iframe.is_zero_sized()
  }

  /// Set current frame size.
  pub fn set_size(&mut self, size: U16Size) -> U16Size {
    self.iframe.set_size(size)
  }

  /// Whether index is inside frame cells.
  pub fn contains_index(&self, index: usize) -> bool {
    self.iframe.contains_index(index)
  }

  /// Whether range is inside frame cells. The range is left-inclusive, right-exclusive.
  pub fn contains_range(&self, range: &Range<usize>) -> bool {
    self.iframe.contains_range(range)
  }

  /// Get a cell.
  ///
  /// # Panics
  ///
  /// If the position is outside of frame shape.
  pub fn get_cell(&self, pos: U16Pos) -> &Cell {
    self.iframe.get_cell(pos)
  }

  /// Try get a cell, non-panic version of [`get_cell`](Frame::get_cell).
  pub fn try_get_cell(&self, pos: U16Pos) -> Option<&Cell> {
    self.iframe.try_get_cell(pos)
  }

  /// Set a cell.
  ///
  /// Returns the old cell.
  ///
  /// # Panics
  ///
  /// If the position is outside of frame shape.
  pub fn set_cell(&mut self, pos: U16Pos, cell: Cell) -> Cell {
    self.iframe.set_cell(pos, cell)
  }

  /// Try set a cell, non-panic version of [`set_cell`](Frame::set_cell).
  pub fn try_set_cell(&mut self, pos: U16Pos, cell: Cell) -> Option<Cell> {
    self.iframe.try_set_cell(pos, cell)
  }

  /// Set an empty cell.
  ///
  /// Returns the old cell.
  ///
  /// # Panics
  ///
  /// If the position is outside of frame shape.
  pub fn set_empty_cell(&mut self, pos: U16Pos) -> Cell {
    self.iframe.set_empty_cell(pos)
  }

  /// Try set an empty cell, non-panic version of [`set_empty_cell`](Frame::set_empty_cell).
  pub fn try_set_empty_cell(&mut self, pos: U16Pos) -> Option<Cell> {
    self.iframe.try_set_empty_cell(pos)
  }

  /// Get all cells.
  pub fn get_cells(&self) -> &Vec<Cell> {
    self.iframe.get_cells()
  }

  /// Get a range of continuously cells.
  ///
  /// # Panics
  ///
  /// If the range is outside of frame shape.
  pub fn get_cells_at(&self, pos: U16Pos, n: usize) -> &[Cell] {
    self.iframe.get_cells_at(pos, n)
  }

  /// Try get a range of continuously cells, non-panic version of
  /// [`get_cells_at`](Frame::get_cells_at).
  pub fn try_get_cells_at(&self, pos: U16Pos, n: usize) -> Option<&[Cell]> {
    self.iframe.try_get_cells_at(pos, n)
  }

  /// Set cells at a range.
  ///
  /// Returns old cells.
  ///
  /// # Panics
  ///
  /// If any positions of `cells` is outside of frame shape.
  pub fn set_cells_at(&mut self, pos: U16Pos, cells: &[Cell]) {
    self.iframe.set_cells_at(pos, cells)
  }

  pub fn set_n_cells_at(&mut self, pos: U16Pos, cell: Cell, n: usize) {
    self.iframe.set_n_cells_at(pos, cell, n)
  }

  /// Try set cells at a range, non-panic version of
  /// [`set_cells_at`](Frame::set_cells_at).
  pub fn try_set_cells_at(
    &mut self,
    pos: U16Pos,
    cells: &[Cell],
  ) -> Option<()> {
    self.iframe.try_set_cells_at(pos, cells)
  }

  pub fn try_set_n_cells_at(
    &mut self,
    pos: U16Pos,
    cell: Cell,
    n: usize,
  ) -> Option<()> {
    self.iframe.try_set_n_cells_at(pos, cell, n)
  }

  /// Get dirty marks.
  pub fn dirty_marks(&self) -> &RoaringBitmap {
    self.iframe.dirty_marks()
  }

  /// Reset/clean all dirty marks.
  ///
  /// NOTE: This method should be called after current frame flushed to
  /// terminal device.
  pub fn reset_dirty_marks(&mut self) {
    self.iframe.reset_dirty_marks()
  }

  /// Get cursor.
  pub fn cursor(&self) -> &Cursor {
    &self.cursor
  }

  /// Set cursor.
  pub fn set_cursor(&mut self, cursor: Cursor) {
    self.cursor = cursor;
  }
}

impl Frame {
  #[cfg(test)]
  /// Get raw symbols of all cells.
  ///
  /// NOTE: This method is mostly for debugging and testing.
  pub fn raw_symbols(&self) -> Vec<Vec<CompactString>> {
    self.iframe.raw_symbols()
  }

  #[cfg(test)]
  /// Get raw symbols of all cells, with printable placeholder for empty symbol ("").
  ///
  /// NOTE: This method is mostly for debugging and testing.
  pub fn raw_symbols_with_placeholder(&self) -> Vec<Vec<CompactString>> {
    self.iframe.raw_symbols_with_placeholder()
  }
}
