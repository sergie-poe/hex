//! Labs › App tracking, on the listener's side: whether the person is in the
//! app a dictation started in, which decides if its cancel keys and Return
//! are Hex's or the app's.
//!
//! The same decision disarms every user cancel path: Toggle's, an extra row's,
//! and Caps Lock's cancel shortcut, Hold mode's Escape (#1817) and Middle mouse
//! dictation's, each of which also stops Labs › Confirm long cancels from
//! asking or counting a press. Labs › YOLO mode's Escape counter
//! (`yolo_mode::note_escape`) is deliberately left alone: it only ever keeps a
//! pending Return from going, so an Escape in another app can only make YOLO
//! more cautious.

use super::*;

/// Whether the cancel keys and Return are Hex's on this pass: always, unless
/// Labs › App tracking is on, a dictation records, and another app than the
/// one it started in is in front. The app in front is asked only then.
pub(super) fn in_start_app(recording: bool, worker: &DictationWorker) -> bool {
    !(recording && crate::labs::app_tracking())
        || keys_armed(
            worker.start_app(),
            crate::dictation::context::frontmost_pid(),
        )
}

/// Whether the keys are Hex's for a recording that started in `start_app`
/// while `frontmost` is in front, with the lab on. Either app unknown fails
/// open: the keys stay Hex's, as with the lab off.
fn keys_armed(start_app: Option<i32>, frontmost: Option<i32>) -> bool {
    match (start_app, frontmost) {
        (Some(start), Some(front)) => start == front,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_are_armed_in_the_start_app_and_unknown_apps_only() {
        assert!(keys_armed(Some(10), Some(10)));
        assert!(!keys_armed(Some(10), Some(11)));
        assert!(keys_armed(None, Some(11)));
        assert!(keys_armed(Some(10), None));
        assert!(keys_armed(None, None));
    }
}
