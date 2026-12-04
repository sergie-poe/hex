//! Labs › Send after pasting: Return pressed once after a dictation finished
//! with its shortcut or with Return has pasted, so a chat box sends the
//! message. Separate from Labs › YOLO mode, which has its own Return (and
//! Escape window) for a shortcut dictation: when YOLO sends a dictation this
//! never does, so one dictation never presses Return twice.

use super::*;

impl DictationWorker {
    /// A capture starts: notes the app in front while a lab that compares
    /// later with where the dictation began is on (Send after pasting returns
    /// there; App tracking compares it with the app in front). Read here,
    /// once per start, so nothing asks macOS with every such lab off.
    pub fn remember_start_app(&self) {
        let start_app = (crate::labs::send_after_pasting() || crate::labs::app_tracking())
            .then(crate::dictation::context::frontmost_pid)
            .flatten();
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .start_app = start_app;
    }

    /// The app (process ID) the capture now recording started in, if known.
    /// Meaningful only while it records.
    pub fn start_app(&self) -> Option<i32> {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .start_app
    }

    /// The app a dictation that its shortcut's own finish (Hold's release, a
    /// locked press) or Return ends should press Return in after its paste,
    /// or `None` when Send after pasting is off or the app is unknown.
    pub fn send_to(&self) -> Option<i32> {
        if !crate::labs::send_after_pasting() {
            return None;
        }
        let start_app = self.start_app();
        if start_app.is_none() {
            tracing::info!(
                reason = "the app it started in is unknown",
                "send after pasting skipped"
            );
        }
        start_app
    }

    /// Like `transcribe`, for a shortcut capture released at `released_at`
    /// (Labs › YOLO mode's Return counts its delay from there), then presses
    /// Return once after the paste if `send_to` (the app the dictation started
    /// in) is still in front.
    pub fn transcribe_then_send(
        &self,
        clip: DictationClip,
        target: TranscriptionTarget,
        context: ContextSnapshot,
        stop_phrase: Option<String>,
        released_at: Instant,
        send_to: Option<i32>,
    ) -> Result<DictationJobId, &'static str> {
        self.submit(
            clip,
            target,
            context,
            None,
            stop_phrase,
            Some(released_at),
            send_to,
        )
    }
}

/// Why Return is not pressed after this paste, or `None` to press it. It
/// goes only to the app the dictation started in (`send_to`), and only for a
/// paste that happened: not copy-only, not empty.
fn skip_reason(
    send_to: i32,
    frontmost: Option<i32>,
    mode: PasteMode,
    text: &str,
) -> Option<&'static str> {
    if matches!(mode, PasteMode::CopyOnly) {
        Some("the dictation was only copied")
    } else if text.trim().is_empty() {
        Some("nothing was pasted")
    } else if frontmost != Some(send_to) {
        Some("another app is in front")
    } else {
        None
    }
}

/// Presses Return once if `send_to` (the app the dictation started in) is
/// still in front after its paste returned. The paster's `Return` waits out
/// the paste's settle window, so the key follows the pasted text, and ends
/// the paste's continuation: the next dictation starts a new message. Logs
/// why it skipped, never the text. Whether Return went.
pub(super) fn after_paste(
    send_to: Option<i32>,
    mode: PasteMode,
    text: &str,
    paste: &mut impl FnMut(&str, PasteMode, Option<&[f32]>) -> Result<String>,
) -> bool {
    let Some(send_to) = send_to else {
        return false;
    };
    let frontmost = crate::dictation::context::frontmost_pid();
    if let Some(reason) = skip_reason(send_to, frontmost, mode, text) {
        tracing::info!(reason, "send after pasting skipped");
        return false;
    }
    match paste("", PasteMode::Return, None) {
        Ok(_) => {
            tracing::info!("send after pasting pressed Return");
            true
        }
        Err(error) => {
            tracing::warn!(%error, "send after pasting could not press Return");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: i32 = 501;

    #[test]
    fn return_follows_a_paste_into_the_app_the_dictation_started_in() {
        let reason = |frontmost, mode, text| skip_reason(START, frontmost, mode, text);
        assert_eq!(reason(Some(START), PasteMode::Continue, "hello"), None);
        assert_eq!(reason(Some(START), PasteMode::Standalone, "hello"), None);
    }

    #[test]
    fn return_is_skipped_when_nothing_was_pasted_into_that_app() {
        let reason = |frontmost, mode, text| skip_reason(START, frontmost, mode, text);
        assert!(reason(Some(START), PasteMode::CopyOnly, "hello").is_some());
        assert!(reason(Some(START), PasteMode::Continue, " \n").is_some());
        // Another app took the front, or none can be named.
        assert!(reason(Some(START + 1), PasteMode::Continue, "hello").is_some());
        assert!(reason(None, PasteMode::Continue, "hello").is_some());
    }
}
