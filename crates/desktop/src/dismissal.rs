use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

pub const UNDO_WINDOW: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct LastDismissed(Mutex<Option<(i64, Instant)>>);

impl LastDismissed {
    pub fn record(&self, article_id: i64, now: Instant) {
        *self.current() = Some((article_id, now));
    }

    pub fn forget(&self) {
        *self.current() = None;
    }

    pub fn recoverable(&self, now: Instant) -> Option<i64> {
        let (article_id, at) = (*self.current())?;
        (now.duration_since(at) < UNDO_WINDOW).then_some(article_id)
    }

    fn current(&self) -> MutexGuard<'_, Option<(i64, Instant)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_latest_dismissal_is_recoverable_and_only_for_a_while() {
        let last = LastDismissed::default();
        let start = Instant::now();
        assert_eq!(last.recoverable(start), None);

        last.record(1, start);
        last.record(2, start + UNDO_WINDOW / 2);
        assert_eq!(last.recoverable(start + UNDO_WINDOW), Some(2));
        assert_eq!(last.recoverable(start + UNDO_WINDOW * 2), None);

        last.record(3, start);
        last.forget();
        assert_eq!(last.recoverable(start), None);
    }
}
