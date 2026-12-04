//! Labs › Finish with Return, on the shortcut machine's side: Return as the
//! key that finishes a hands-free recording. The tap swallows the key only
//! while `TapPolicy` says so, and the machine acts only while armed with the
//! same decision, so a disarmed Return is neither swallowed nor acted on.

use super::*;

/// Labs › Finish with Return's keys: Return or keypad Enter with no modifier
/// held. A laptop's Enter (Fn-Return) reports the Fn flag, which names no
/// modifier here.
pub(in crate::suppression) fn is_finish_key(code: u16, flags: u64) -> bool {
    let flags = if code == KEYPAD_ENTER_KEY_CODE {
        flags & !crate::app_settings::FUNCTION_KEY_MASK
    } else {
        flags
    };
    RETURN_KEY_CODES.contains(&code) && flags & HOTKEY_MODIFIERS_MASK == 0
}

const KEYPAD_ENTER_KEY_CODE: u16 = 76;

impl DictationHotkey {
    /// Arms or disarms the cancel keys for this machine (Labs › App tracking
    /// disarms them while another app is in front). Disarmed, none of them
    /// cancels it and the tap claims none, whatever the state.
    pub fn set_cancel_armed(&mut self, armed: bool) {
        self.cancel_armed = armed;
    }

    /// Arms or disarms Labs › Finish with Return for this machine. Disarmed,
    /// Return never finishes it, whatever the state.
    pub fn set_finish_armed(&mut self, armed: bool) {
        self.finish_armed = armed;
    }

    /// Whether `event` is the fresh Return press that finishes this machine's
    /// locked recording as the shortcut's second tap would. Only while armed
    /// (the tap kept the key from the app), and never for a dictation shortcut
    /// on Return itself, which finishes through `trigger_pressed`.
    pub(super) fn finishes_locked(&self, event: InputEvent, fresh_key_down: bool) -> bool {
        if !(fresh_key_down && self.finish_armed && matches!(self.state, State::Locked)) {
            return false;
        }
        matches!(event, InputEvent::Key { code, down: true, flags }
            if is_finish_key(code, flags) && !self.binding.matches_key_press(code, flags))
    }
}
