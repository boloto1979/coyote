use std::collections::{HashSet, VecDeque};

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Place {
    pub current: usize,
    pub total: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journal {
    finished: usize,
    queue: VecDeque<i64>,
}

impl Journal {
    pub fn new(article_ids: impl IntoIterator<Item = i64>) -> Self {
        Self {
            finished: 0,
            queue: article_ids.into_iter().collect(),
        }
    }

    pub fn current(&self) -> Option<i64> {
        self.queue.front().copied()
    }

    pub fn upcoming(&self) -> Option<i64> {
        self.queue.get(1).copied()
    }

    pub fn place(&self) -> Place {
        Place {
            current: self.finished + 1,
            total: self.finished + self.queue.len(),
        }
    }

    pub fn advance(&mut self) -> Option<i64> {
        if self.queue.pop_front().is_some() {
            self.finished += 1;
        }
        self.current()
    }

    pub fn play_now(&mut self, article_id: i64) {
        if self.current() == Some(article_id) {
            return;
        }
        self.advance();
        self.discard(article_id);
        self.queue.push_front(article_id);
    }

    pub fn discard(&mut self, article_id: i64) {
        self.queue.retain(|queued| *queued != article_id);
    }

    pub fn keep_only(&mut self, article_ids: &HashSet<i64>) {
        self.queue.retain(|queued| article_ids.contains(queued));
    }
}
