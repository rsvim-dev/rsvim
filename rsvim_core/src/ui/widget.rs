//! Basic atom of all UI components.

pub mod cmdline;
pub mod cursor;
pub mod panel;
pub mod window;
use crate::hl::ColorSchemeManagerArc;
use crate::syntax::SyntaxManagerArc;
use crate::ui::canvas::Canvas;

#[cfg(test)]
mod window_tests;

#[derive(Debug)]
pub struct WidgetContext {
  pub syntax_manager: SyntaxManagerArc,
  pub colorscheme_manager: ColorSchemeManagerArc,
}

impl WidgetContext {
  pub fn new(
    syntax_manager: SyntaxManagerArc,
    colorscheme_manager: ColorSchemeManagerArc,
  ) -> Self {
    Self {
      syntax_manager,
      colorscheme_manager,
    }
  }
}

/// Base trait for all UI widgets.
pub trait Widgetable {
  /// Draw the widget to canvas, on the specific shape.
  fn draw(&self, _canvas: &mut Canvas, _context: &WidgetContext) {
    // Do nothing.
  }
}
