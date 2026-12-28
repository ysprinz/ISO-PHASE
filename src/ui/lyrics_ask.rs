//! Each active Studio session owns one cancellation sender. Dropping it also
//! aborts provider requests on A → B → A, where checking the song ID alone fails.
use tokio::sync::watch;
#[derive(Default)]
pub struct Session(Option<(String, watch::Sender<()>)>);
impl Session {
    pub fn id(&self) -> Option<&str> {
        self.0.as_ref().map(|v| v.0.as_str())
    }
    pub fn start(&mut self, id: &str) {
        self.0 = Some((id.to_owned(), watch::channel(()).0));
    }
    pub fn stop(&mut self) {
        self.0 = None;
    }
    pub fn ticket(&self) -> watch::Receiver<()> {
        self.0
            .as_ref()
            .map(|v| v.1.subscribe())
            .unwrap_or_else(|| watch::channel(()).1)
    }
}

/// Custom-lyrics edits (saves and resets) per song, numbered in the order they're made.
/// Lyrics asked for before a song's newest edit answer from before it: those, and an
/// older edit's own answer, are left out, so what was picked or reset last stays.
#[derive(Default)]
pub struct LyricEdits {
    last: u64,
    newest: std::collections::HashMap<String, u64>,
}

impl LyricEdits {
    /// Number a new edit of `video_id`'s lyrics.
    pub fn begin(&mut self, video_id: &str) -> u64 {
        self.last += 1;
        self.newest.insert(video_id.to_owned(), self.last);
        self.last
    }

    /// `video_id`'s newest edit (0 for none), sent with a request for its lyrics.
    pub fn of(&self, video_id: &str) -> u64 {
        self.newest.get(video_id).copied().unwrap_or(0)
    }

    /// An answer asked for at `edit` is up to date: no edit of `video_id` came after it.
    pub fn current(&self, video_id: &str, edit: u64) -> bool {
        edit >= self.of(video_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_and_suspended_requests_cannot_continue() {
        let mut session = Session::default();
        assert!(session.ticket().has_changed().is_err());
        for id in ["a", "b", "a", "a"] {
            let old = session.ticket();
            session.start(id);
            assert!(old.has_changed().is_err());
            assert_eq!(session.ticket().has_changed().ok(), Some(false));
        }
        let old = session.ticket();
        session.stop();
        assert!(old.has_changed().is_err());
    }

    #[test]
    fn answers_from_before_a_newer_edit_are_left_out() {
        let mut e = super::LyricEdits::default();
        // Asked before anything was saved: up to date until an edit.
        let asked = e.of("a");
        assert!(e.current("a", asked));
        let save = e.begin("a");
        assert!(
            !e.current("a", asked),
            "a look from before the save doesn't undo it"
        );
        assert!(e.current("a", save));
        let reset = e.begin("a");
        assert!(
            !e.current("a", save),
            "an older save doesn't undo the reset"
        );
        assert!(e.current("a", reset));
        // Another song's edits don't touch this one's.
        e.begin("b");
        assert!(e.current("a", reset));
        assert_eq!(e.of("c"), 0);
    }
}
