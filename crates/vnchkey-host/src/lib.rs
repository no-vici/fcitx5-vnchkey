//! `vnchkey-host` — platform-independent host policy & headless dispatcher for vnchKey.
//!
//! Centralizes `Pass` / `Consume` dispatch, `InputAction` plans, and `caret_back`
//! tracking for LabanKey-style post-commit caret editing without any OS APIs.

use vnchkey_core::engine::{Engine, EngineConfig};

/// Normalized key event passed by platform front ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKey {
    Char(char),
    Backspace,
    Escape,
    Left,
    Right,
    Reset,
}

/// Output action plan returned to the platform front end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    Backspace(usize),
    ForwardDelete(usize),
    Text(String),
}

/// Dispatch decision for a key event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dispatch {
    Pass,
    Consume(Vec<InputAction>),
}

/// Platform-independent key dispatcher owning an `Engine` and `caret_back` state.
pub struct HostDispatcher {
    pub engine: Engine,
    pub caret_back: usize,
}

impl HostDispatcher {
    pub fn new(config: EngineConfig) -> Self {
        Self {
            engine: Engine::new(config),
            caret_back: 0,
        }
    }

    pub fn dispatch(&mut self, key: HostKey, timestamp_ms: f64) -> Dispatch {
        match key {
            HostKey::Left => {
                if !self.engine.current_word().is_empty() {
                    self.engine.reset();
                    self.caret_back = 0;
                } else {
                    self.caret_back = self.caret_back.saturating_add(1);
                }
                Dispatch::Pass
            }
            HostKey::Right => {
                if !self.engine.current_word().is_empty() {
                    self.engine.reset();
                    self.caret_back = 0;
                } else {
                    self.caret_back = self.caret_back.saturating_sub(1);
                }
                Dispatch::Pass
            }
            HostKey::Reset => {
                self.engine.reset();
                self.caret_back = 0;
                Dispatch::Pass
            }
            HostKey::Backspace => {
                if self.caret_back > 0 {
                    self.engine.reset();
                    self.caret_back = 0;
                    return Dispatch::Pass;
                }
                self.engine.handle_backspace();
                Dispatch::Pass
            }
            HostKey::Escape => {
                if self.caret_back > 0 {
                    self.caret_back = 0;
                    return Dispatch::Pass;
                }
                if let Some(out) = self.engine.undo_to_raw() {
                    let mut actions = Vec::new();
                    if out.backspaces > 0 {
                        actions.push(InputAction::Backspace(out.backspaces));
                    }
                    if !out.commit_text.is_empty() {
                        actions.push(InputAction::Text(out.commit_text));
                    }
                    Dispatch::Consume(actions)
                } else {
                    Dispatch::Pass
                }
            }
            HostKey::Char(ch) => {
                if self.caret_back > 0 {
                    if let Some(edit) = self.engine.edit_at_caret_diff(self.caret_back, ch) {
                        self.caret_back = edit.new_caret_back;
                        let mut actions = Vec::new();
                        if edit.forward_deletes > 0 {
                            actions.push(InputAction::ForwardDelete(edit.forward_deletes));
                        }
                        if edit.backspaces > 0 {
                            actions.push(InputAction::Backspace(edit.backspaces));
                        }
                        if !edit.commit_text.is_empty() {
                            actions.push(InputAction::Text(edit.commit_text));
                        }
                        return Dispatch::Consume(actions);
                    }
                    self.caret_back = 0;
                    self.engine.reset();
                }

                let out = self.engine.process_key(ch, timestamp_ms);
                if out.consumed {
                    let mut actions = Vec::new();
                    if out.backspaces > 0 {
                        actions.push(InputAction::Backspace(out.backspaces));
                    }
                    if !out.commit_text.is_empty() {
                        actions.push(InputAction::Text(out.commit_text));
                    }
                    Dispatch::Consume(actions)
                } else {
                    Dispatch::Pass
                }
            }
        }
    }

    /// Dispatches a character edit using SurroundingText (`before_caret` and `after_caret`)
    /// when the user clicks the mouse into an existing word.
    pub fn dispatch_surrounding_text(
        &mut self,
        before_caret: &str,
        after_caret: &str,
        ch: char,
    ) -> Dispatch {
        if let Some(edit) = self.engine.edit_at_surrounding_text(before_caret, after_caret, ch) {
            self.caret_back = edit.new_caret_back;
            let mut actions = Vec::new();
            if edit.forward_deletes > 0 {
                actions.push(InputAction::ForwardDelete(edit.forward_deletes));
            }
            if edit.backspaces > 0 {
                actions.push(InputAction::Backspace(edit.backspaces));
            }
            if !edit.commit_text.is_empty() {
                actions.push(InputAction::Text(edit.commit_text));
            }
            Dispatch::Consume(actions)
        } else {
            Dispatch::Pass
        }
    }

    /// Exports the recent keystroke timeline as a ready-to-paste Rust unit test.
    pub fn export_rust_test_case(&self) -> String {
        self.engine.export_rust_test_case()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vnchkey_core::engine::InputMethod;

    #[test]
    fn headless_caret_edit_flow() {
        let mut cfg = EngineConfig::default();
        cfg.method = InputMethod::Telex;
        cfg.auto_restore_english = false;
        let mut host = HostDispatcher::new(cfg);
        let mut ts = 100.0;

        for ch in "don ".chars() {
            host.dispatch(HostKey::Char(ch), ts);
            ts += 25.0;
        }
        assert_eq!(host.caret_back, 0);

        // Move caret left 1 char (before trailing space)
        assert_eq!(host.dispatch(HostKey::Left, ts), Dispatch::Pass);
        assert_eq!(host.caret_back, 1);

        // Type 's' -> edits "don" to "dón"
        let d = host.dispatch(HostKey::Char('s'), ts + 25.0);
        assert_eq!(
            d,
            Dispatch::Consume(vec![
                InputAction::Backspace(2),
                InputAction::Text("ón".to_string()),
            ])
        );
        assert_eq!(host.caret_back, 1);
    }
}
