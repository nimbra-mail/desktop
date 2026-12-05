//! Nested labels ("Finance/Investing") as a tree: each under its parent, by its own name.

/// One label as the tree shows it.
pub struct Node<T> {
    pub item: T,
    pub depth: usize,
    /// Its name under its parent ("Investing").
    pub name: String,
    /// Labels are listed under it.
    pub parent: bool,
    /// Its topmost parent (or itself), whose tint it takes.
    pub root: T,
    /// Its whole name in lower case, which its fold is kept under.
    pub path: String,
}

/// `labels` (with their whole names) in tree order, siblings as given. Those under a
/// folded parent are left out, except `keep` and its parents.
pub fn arrange<T: Copy + PartialEq>(
    labels: &[(T, String)],
    folded: impl Fn(&str) -> bool,
    keep: T,
) -> Vec<Node<T>> {
    let keys: Vec<String> = labels.iter().map(|(_, n)| n.to_lowercase()).collect();
    // Each one's listed parents, nearest first.
    let parents = |i: usize| -> Vec<usize> {
        let key = &keys[i];
        key.match_indices('/')
            .rev()
            .filter_map(|(cut, _)| keys.iter().position(|k| *k == key[..cut]))
            .collect()
    };
    let chains: Vec<Vec<usize>> = (0..labels.len()).map(parents).collect();
    let kept: Vec<usize> = match labels.iter().position(|(item, _)| *item == keep) {
        Some(at) => chains[at].iter().copied().chain([at]).collect(),
        None => Vec::new(),
    };
    let mut order: Vec<usize> = (0..labels.len())
        .filter(|i| kept.contains(i) || !chains[*i].iter().any(|&p| folded(&keys[p])))
        .collect();
    // Under its parents: by the places of its parents, top down, then its own.
    order.sort_by_key(|&i| {
        chains[i]
            .iter()
            .rev()
            .copied()
            .chain([i])
            .collect::<Vec<_>>()
    });
    order
        .into_iter()
        .map(|i| {
            let (item, name) = &labels[i];
            let chain = &chains[i];
            Node {
                item: *item,
                depth: chain.len(),
                name: chain
                    .first()
                    .and_then(|&p| name.get(keys[p].len() + 1..))
                    .unwrap_or(name)
                    .to_string(),
                parent: chains.iter().any(|c| c.first() == Some(&i)),
                root: labels[*chain.last().unwrap_or(&i)].0,
                path: keys[i].clone(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(folded: &str, keep: usize) -> Vec<String> {
        let names = [
            "Finance/Tax",
            "Garden",
            "Finance",
            "Finance/Bank/Old",
            "Finance/Bank",
        ];
        let labels: Vec<_> = names.iter().map(|n| n.to_string()).enumerate().collect();
        arrange(&labels, |p| p == folded, keep)
            .iter()
            .map(|n| format!("{}{} {}", "-".repeat(n.depth), n.name, n.root))
            .collect()
    }

    #[test]
    fn nested_labels_sit_under_their_parents_in_their_tint() {
        assert_eq!(
            tree("", 9),
            ["Garden 1", "Finance 2", "-Tax 2", "-Bank 2", "--Old 2"]
        );
    }

    #[test]
    fn a_folded_parent_hides_all_but_the_open_label() {
        assert_eq!(tree("finance", 9), ["Garden 1", "Finance 2"]);
        assert_eq!(
            tree("finance", 3),
            ["Garden 1", "Finance 2", "-Bank 2", "--Old 2"]
        );
    }
}
