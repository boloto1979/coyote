use std::collections::HashSet;

use app_core::{Journal, Place};

fn place(current: usize, total: usize) -> Place {
    Place { current, total }
}

#[test]
fn articles_play_in_order_until_the_end() {
    let mut journal = Journal::new([1, 2]);
    assert_eq!(journal.current(), Some(1));
    assert_eq!(journal.upcoming(), Some(2));
    assert_eq!(journal.place(), place(1, 2));

    assert_eq!(journal.advance(), Some(2));
    assert_eq!(journal.upcoming(), None);
    assert_eq!(journal.place(), place(2, 2));
    assert_eq!(journal.advance(), None);
}

#[test]
fn articles_that_leave_the_list_leave_the_queue() {
    let mut journal = Journal::new([1, 2, 3, 4]);
    journal.advance();
    journal.keep_only(&HashSet::from([1, 2, 4]));
    assert_eq!(journal.current(), Some(2));
    assert_eq!(journal.upcoming(), Some(4));
    assert_eq!(journal.place(), place(2, 3));

    journal.keep_only(&HashSet::from([4]));
    assert_eq!(journal.current(), Some(4));
    assert_eq!(journal.place(), place(2, 2));

    journal.keep_only(&HashSet::new());
    assert_eq!(journal.current(), None);
}

#[test]
fn unreadable_article_is_discarded_before_its_turn() {
    let mut journal = Journal::new([1, 2, 3]);
    journal.discard(2);
    assert_eq!(journal.current(), Some(1));
    assert_eq!(journal.upcoming(), Some(3));
    assert_eq!(journal.place(), place(1, 2));
}

#[test]
fn chosen_article_plays_now_and_the_others_keep_their_order() {
    let mut journal = Journal::new([1, 2, 3, 4]);
    journal.play_now(3);
    assert_eq!(journal.current(), Some(3));
    assert_eq!(journal.place(), place(2, 4));
    assert_eq!(journal.advance(), Some(2));
    assert_eq!(journal.advance(), Some(4));

    journal.play_now(4);
    assert_eq!(journal.place(), place(4, 4));
    journal.play_now(1);
    assert_eq!(journal.current(), Some(1));
    assert_eq!(journal.place(), place(5, 5));
}
