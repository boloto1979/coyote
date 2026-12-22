use std::collections::HashMap;

use crate::model::NewArticle;

pub const MAX_PER_SITE: usize = 10;
pub const MAX_PER_DAY: usize = 30;

pub fn select(candidates: Vec<Vec<NewArticle>>, used: &[(i64, usize)]) -> Vec<NewArticle> {
    let mut used_by_site: HashMap<i64, usize> = used.iter().copied().collect();
    let total_used: usize = used_by_site.values().sum();
    let capacity = MAX_PER_DAY.saturating_sub(total_used);

    let mut queues: Vec<_> = candidates.into_iter().map(Vec::into_iter).collect();
    let mut selected = Vec::new();

    while selected.len() < capacity {
        let before = selected.len();
        for queue in &mut queues {
            if selected.len() == capacity {
                break;
            }
            let Some(article) = queue.next() else {
                continue;
            };
            let count = used_by_site.entry(article.site_id).or_default();
            if *count < MAX_PER_SITE {
                *count += 1;
                selected.push(article);
            }
        }
        if selected.len() == before {
            break;
        }
    }

    selected
}
