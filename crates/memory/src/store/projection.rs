//! Read-only projections over the same settled links. Context is transient.
use super::{tokenize, MemoryStore, Vadugwi, WordId, FEELING, FIT_SCALE};
use std::collections::{BTreeMap, BTreeSet};
/// A visible part of the word web around one input word.
pub struct WebView {
    /// Root of the two-hop neighborhood.
    pub focus: String,
    /// One copy of each undirected edge.
    pub edges: Vec<WebEdge>,
}
/// One learned edge and its contextual projection.
pub struct WebEdge {
    /// First endpoint.
    pub a: String,
    /// Second endpoint.
    pub b: String,
    /// Count of settled meetings.
    pub shared: u32,
    /// Normalized excess meetings above chance.
    pub base: f64,
    /// Display weight after topic and affect modulation.
    pub context: f64,
    /// Whether the current participant personally supplied the link before.
    pub personal: bool,
    /// Association with other cues.
    pub support: f64,
    /// Proximity to the running affect estimate.
    pub fit: f64,
}

impl MemoryStore {
    fn prior_id(&self, id: WordId) -> Option<WordId> {
        self.fresh.web.id(self.all.web.word(id))
    }
    fn settled_count(&self, id: WordId) -> u32 {
        self.all.web.weight(id).count.saturating_sub(
            self.prior_id(id)
                .map_or(0, |n| self.fresh.web.weight(n).count),
        )
    }
    fn edge(&self, a: WordId, b: WordId) -> (u32, f64, Vadugwi) {
        let all = &self.all.web;
        let mut tie = all.tie_of(a, b);
        if tie.count == 0 {
            return (0, 0., Vadugwi::NEUTRAL);
        }
        if let (Some(x), Some(y)) = (self.prior_id(a), self.prior_id(b)) {
            let fresh = self.fresh.web.tie_of(x, y);
            tie.count = tie.count.saturating_sub(fresh.count);
            for (v, delta) in tie.felt.iter_mut().zip(fresh.felt) {
                *v -= delta
            }
        }
        let n = all.met().saturating_sub(self.fresh.web.met()).max(1);
        let product = f64::from(self.settled_count(a)) * f64::from(self.settled_count(b));
        let base = (f64::from(tie.count) - product / f64::from(n)).max(0.) / product.max(1.).sqrt();
        (tie.count, base, tie.feeling())
    }
    fn spokes(&self, id: WordId) -> Vec<WordId> {
        let w = &self.all.web;
        let mut v = Vec::new();
        for &b in w.neighbors(id) {
            let (n, base, _) = self.edge(id, b);
            if n >= 3
                && base > 0.
                && self.settled_count(b) >= 20
                && w.word(b).chars().all(char::is_alphabetic)
                && w.word(b).len() <= 30
            {
                v.push((b, base))
            }
        }
        v.sort_unstable_by(|(a, s), (b, t)| {
            t.total_cmp(s).then_with(|| w.word(*a).cmp(w.word(*b)))
        });
        v.into_iter().take(16).map(|(b, _)| b).collect()
    }
    /// Draw up to six overlapping neighborhoods. The screen never trains
    /// the voice. Its link set is fixed by settled counts, not by context.
    pub fn web_views(
        &self,
        who: &str,
        text: &str,
        prior: &[(String, f64)],
        mood: Vadugwi,
    ) -> Vec<WebView> {
        let w = &self.all.web;
        let mut cues = BTreeMap::new();
        for (word, weight) in prior.iter().take(12) {
            if let Some(id) = w.id(word) {
                cues.insert(id, *weight * 0.55);
            }
        }
        let mut candidates = Vec::new();
        let mut seen = BTreeSet::new();
        for word in tokenize(text) {
            if let Some(id) = w.id(&word) {
                cues.insert(id, 1.);
                if self.settled_count(id) >= 20
                    && word.len() <= 30
                    && word.chars().all(char::is_alphabetic)
                    && seen.insert(id)
                {
                    candidates.push(id);
                }
            }
        }
        // Bound the number of neighborhood searches on long private inputs.
        // Every cue still contributes, including words at the end.
        if candidates.len() > 64 {
            candidates = (0..64)
                .map(|i| candidates[i * (candidates.len() - 1) / 63])
                .collect();
        }
        let mut roots: Vec<_> = candidates
            .into_iter()
            .map(|a| {
                let mass = cues
                    .iter()
                    .filter(|(b, _)| **b != a)
                    .map(|(&b, &s)| s * self.edge(a, b).1)
                    .sum::<f64>();
                (a, mass)
            })
            .collect();
        roots.sort_by(|(a, u), (b, v)| v.total_cmp(u).then_with(|| w.word(*a).cmp(w.word(*b))));
        let mut cache = BTreeMap::new();
        let mut out = Vec::new();
        for (root, _) in roots.into_iter().take(8) {
            let mut pairs = Vec::new();
            let mut nodes = BTreeSet::from([root]);
            let branches: Vec<_> = cache
                .entry(root)
                .or_insert_with(|| self.spokes(root))
                .iter()
                .take(6)
                .copied()
                .collect();
            for &b in &branches {
                pairs.push((root, b));
                nodes.insert(b);
            }
            for &a in &branches {
                let mut added = 0;
                for &b in cache.entry(a).or_insert_with(|| self.spokes(a)).iter() {
                    if nodes.insert(b) {
                        pairs.push((a, b));
                        added += 1;
                    }
                    if added == 2 {
                        break;
                    }
                }
            }
            let mut cross = Vec::new();
            for (i, &a) in branches.iter().enumerate() {
                for &b in &branches[..i] {
                    let (n, s, _) = self.edge(a, b);
                    if n >= 3 && s > 0. {
                        cross.push((s, a, b));
                    }
                }
            }
            cross.sort_by(|x, y| y.0.total_cmp(&x.0));
            pairs.extend(cross.into_iter().take(4).map(|(_, a, b)| (a, b)));
            if pairs.is_empty() {
                continue;
            }
            let edges = pairs
                .into_iter()
                .map(|(a, b)| {
                    let (shared, base, feeling) = self.edge(a, b);
                    let fit = (-feeling.distance_sq(mood, &FEELING).sqrt() / FIT_SCALE).exp();
                    let support = cues
                        .iter()
                        .filter(|(id, _)| **id != root)
                        .map(|(&id, &s)| {
                            if id == a || id == b {
                                s
                            } else {
                                s * self.edge(id, b).1
                            }
                        })
                        .sum::<f64>();
                    let personal = self.all.people.get(who).is_some_and(|p| {
                        match (p.web.id(w.word(a)), p.web.id(w.word(b))) {
                            (Some(x), Some(y)) => p.web.tie_of(x, y).count >= 2,
                            _ => false,
                        }
                    });
                    let context = base
                        * (0.4
                            + 0.6 * fit
                            + 1.3 * support / (0.04 + support)
                            + if personal { 0.4 } else { 0. });
                    WebEdge {
                        a: w.word(a).to_owned(),
                        b: w.word(b).to_owned(),
                        shared,
                        base,
                        context,
                        personal,
                        support,
                        fit,
                    }
                })
                .collect();
            out.push(WebView {
                focus: w.word(root).to_owned(),
                edges,
            });
            if out.len() == 6 {
                break;
            }
        }
        out
    }
}
