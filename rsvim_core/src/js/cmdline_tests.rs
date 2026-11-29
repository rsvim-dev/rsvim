use crate::js::cmdline::send_cmdline_message;
use crate::prelude::*;
use crate::tests::js::make_editor;

#[test]
#[cfg_attr(miri, ignore)]
fn message_lands_in_history_without_a_tui() {
  crate::tests::log::init();
  let editor = make_editor();
  send_cmdline_message(&editor, "hello".to_string());
  let history = lock!(editor.cmdline_text)
    .message_history()
    .iter()
    .cloned()
    .collect::<Vec<String>>();
  assert_eq!(history, vec!["hello".to_string()]);
}
