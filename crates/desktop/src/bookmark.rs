use serde::{Deserialize, Serialize};

const SHORTEST: f64 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub article_id: i64,
    position: f64,
    duration: f64,
}

impl Bookmark {
    pub fn new(article_id: i64, position: f64, duration: f64) -> Option<Self> {
        (position >= SHORTEST && position < duration).then_some(Self {
            article_id,
            position,
            duration,
        })
    }

    pub fn fraction(self) -> f64 {
        (self.position / self.duration).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_started_and_unfinished_audio_is_kept() {
        assert_eq!(Bookmark::new(1, 0.0, 0.0), None);
        assert_eq!(Bookmark::new(1, 2.9, 60.0), None);
        assert_eq!(Bookmark::new(1, 60.0, 60.0), None);
        let half = Bookmark::new(1, 30.0, 60.0).map(Bookmark::fraction);
        assert_eq!(half, Some(0.5));
    }
}
