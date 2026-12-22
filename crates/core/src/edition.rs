use std::collections::HashMap;

use crate::model::NewArticle;

#[derive(Debug, Default)]
pub struct Selection {
    pub chosen: Vec<NewArticle>,
    pub leftover: Vec<NewArticle>,
}

pub fn select(candidates: Vec<Vec<NewArticle>>, used: &[(i64, usize)], limit: usize) -> Selection {
    let mut used_by_site: HashMap<i64, usize> = used.iter().copied().collect();
    let capacity = limit.saturating_sub(used_by_site.values().sum());
    let mut queues: Vec<_> = candidates
        .into_iter()
        .map(|articles| articles.into_iter().peekable())
        .collect();
    let mut chosen = Vec::new();

    while chosen.len() < capacity {
        let least_served = queues
            .iter_mut()
            .filter_map(|queue| {
                let site_id = queue.peek()?.site_id;
                Some((used_by_site.get(&site_id).copied().unwrap_or(0), queue))
            })
            .min_by_key(|(count, _)| *count);
        let Some(article) = least_served.and_then(|(_, queue)| queue.next()) else {
            break;
        };
        *used_by_site.entry(article.site_id).or_default() += 1;
        chosen.push(article);
    }

    Selection {
        chosen,
        leftover: queues.into_iter().flatten().collect(),
    }
}
