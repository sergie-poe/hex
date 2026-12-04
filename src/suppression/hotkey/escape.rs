//! Escape as a dictation shortcut's cancel: while a held capture passed the
//! hold threshold, or hands-free with Labs › Middle mouse dictation, and
//! only while the cancel keys are armed (Labs › App tracking).

use super::*;

impl DictationHotkey {
    /// Hold mode's cancel: Escape while the shortcut is still held, once the
    /// hold threshold made the press Hex's. Earlier, Escape may belong to a
    /// chord such as Option-Escape; a hands-free capture never takes it, as
    /// Escape there may be meant for the app in front (#786).
    pub(super) fn escape_cancels_hold(&self, now: CaptureInstant) -> bool {
        self.cancel_armed
            && !self.toggle
            && matches!(self.state, State::Recording { started_at, .. }
                if now.duration_since(started_at) >= MINIMUM_HOLD_DURATION)
    }

    /// Labs › Middle mouse dictation's cancel: Escape while this machine
    /// records hands-free, whichever input locked it.
    pub(super) fn escape_cancels_locked(&self) -> bool {
        self.cancel_armed && self.escape_cancels_lock && self.is_locked()
    }

    /// Whether the tap keeps Escape from the app in front at `now`: it
    /// cancels this machine's held capture, or its hands-free one while
    /// Labs › Middle mouse dictation is on.
    pub fn takes_escape(&self, now: CaptureInstant) -> bool {
        self.escape_cancels_hold(now) || self.escape_cancels_locked()
    }

    /// An Escape a recording machine saw and did nothing with, and why.
    pub(super) fn log_ignored_escape(&self, now: CaptureInstant) {
        let reason = match self.state {
            State::Recording { .. } | State::Locked if !self.cancel_armed => {
                "another app is in front (Labs › App tracking)"
            }
            State::Recording { .. } if self.toggle => "Toggle's cancel shortcut is another key",
            State::Recording { .. } => "before the hold threshold",
            State::Locked if self.toggle || self.cancel_in_any_mode => {
                "the cancel shortcut is another key"
            }
            State::Locked => "a hands-free capture in Hold mode has no cancel",
            _ => return,
        };
        let after_press_ms = match self.state {
            State::Recording { started_at, .. } => Some(signed_ms(now, started_at)),
            _ => None,
        };
        tracing::info!(
            shortcut = "dictation",
            reason,
            after_press_ms,
            "Escape ignored while recording"
        );
    }
}
