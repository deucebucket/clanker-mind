//! Offline search over observed question transitions. No phrase dictionary.
//! A node is the previous two tokens. Prefix and suffix costs account for
//! opening and closing the question even when the cues are in its middle.
use super::{fresh_pair, fresh_token, opens, Token, Voice, FIRST_WORD, START, TURN};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

type Edge = (usize, u64);
const QUESTION: Token = 2;
const NONE: usize = usize::MAX;
const INF: u64 = u64::MAX / 4;
#[derive(Default)]
struct Node {
    forward: Vec<Edge>,
    backward: Vec<Edge>,
    pair: (Token, Token),
}

/// A temporary index of settled word pairs used in questions.
pub struct Inquiry<'a> {
    voice: &'a Voice,
    fresh: &'a Voice,
    nodes: Vec<Node>,
    by_word: Vec<Vec<usize>>,
    prefix: Vec<Edge>,
    suffix: Vec<Edge>,
}

fn distances(nodes: &[Node], reverse: bool) -> Vec<Edge> {
    let mut dist = vec![(NONE, INF); nodes.len()];
    let mut queue = BinaryHeap::new();
    for (i, n) in nodes.iter().enumerate() {
        let (a, b) = n.pair;
        if if reverse {
            b == QUESTION
        } else {
            a == b && matches!(a, START | TURN)
        } {
            dist[i] = (NONE, 0);
            queue.push(Reverse((0, i)));
        }
    }
    while let Some(Reverse((cost, i))) = queue.pop() {
        if cost != dist[i].1 {
            continue;
        }
        let n = &nodes[i];
        for &(j, w) in if reverse { &n.backward } else { &n.forward } {
            if cost + w < dist[j].1 {
                dist[j] = (i, cost + w);
                queue.push(Reverse((cost + w, j)));
            }
        }
    }
    dist
}

impl<'a> Inquiry<'a> {
    pub(crate) fn new(voice: &'a Voice, fresh: &'a Voice) -> Self {
        let mut nodes = Vec::new();
        let mut ids = HashMap::new();
        let valid: Vec<_> = (0..voice.words.len())
            .map(|i| {
                i >= FIRST_WORD as usize
                    && voice.settled_uses(i as Token, fresh) >= 20
                    && voice.words[i]
                        .chars()
                        .all(|c| c.is_alphabetic() || c == '\'')
            })
            .collect();
        let eligible = |t: Token| valid.get(t as usize).copied().unwrap_or(false);
        let mut pairs: Vec<_> = voice.two.iter().filter(|(_, f)| f.asked > 0).collect();
        pairs.sort_unstable_by_key(|(k, _)| **k);
        for (&(a, b), f) in pairs {
            if !(eligible(a) || matches!(a, START | TURN))
                || !(eligible(b) || a == b && matches!(b, START | TURN))
            {
                continue;
            }
            let recent = fresh.two.get(&fresh_pair(fresh, voice, (a, b)));
            let total = f.asked.saturating_sub(recent.map_or(0, |r| r.asked));
            if total == 0 {
                continue;
            }
            for (&c, s) in &f.next {
                if c != QUESTION && !eligible(c) || c == b || c == QUESTION && opens(b) {
                    continue;
                }
                let held = recent
                    .and_then(|r| r.next.get(&fresh_token(fresh, voice, c)))
                    .map_or(0, |s| s.asked);
                let count = s.asked.saturating_sub(held);
                if count == 0
                    || eligible(b) && eligible(c) && voice.settled_transition(b, c, fresh) < 2
                {
                    continue;
                }
                let mut id = |pair| {
                    *ids.entry(pair).or_insert_with(|| {
                        nodes.push(Node {
                            pair,
                            ..Node::default()
                        });
                        nodes.len() - 1
                    })
                };
                let from = id((a, b));
                let to = id((b, c));
                let cost =
                    (1000.0 * ((f64::from(total) + 2.) / f64::from(count)).ln()).round() as u64 + 1;
                nodes[from].forward.push((to, cost));
                nodes[to].backward.push((from, cost));
            }
        }
        let prefix = distances(&nodes, false);
        let suffix = distances(&nodes, true);
        let mut by_word = vec![Vec::new(); voice.words.len()];
        for (i, n) in nodes.iter().enumerate() {
            if prefix[i].1 < INF && suffix[i].1 < INF {
                by_word[n.pair.1 as usize].push(i);
            }
        }
        Self {
            voice,
            fresh,
            nodes,
            by_word,
            prefix,
            suffix,
        }
    }

    fn support(&self, i: usize, via: Token) -> u32 {
        let pair = self.nodes[i].pair;
        let count = |v: &Voice, p, t| {
            v.far
                .get(&p)
                .and_then(|f| f.next.get(&t))
                .copied()
                .unwrap_or(0)
        };
        count(self.voice, pair, via).saturating_sub(count(
            self.fresh,
            fresh_pair(self.fresh, self.voice, pair),
            fresh_token(self.fresh, self.voice, via),
        ))
    }

    // Meet in the middle. Charge for a whole question, including both
    // boundaries. A bridge discount never creates an unobserved transition.
    fn connect(&self, start: Token, end: Token, via: Option<Token>) -> Option<(u64, Vec<Token>)> {
        let mut queues = [BinaryHeap::new(), BinaryHeap::new()];
        let mut dist = [HashMap::new(), HashMap::new()];
        for (side, token) in [start, end].into_iter().enumerate() {
            for &i in &self.by_word[token as usize] {
                let cost = if side == 0 {
                    self.prefix[i].1
                } else {
                    self.suffix[i].1
                };
                dist[side].insert(i, (NONE, cost));
                queues[side].push(Reverse((cost, i)));
            }
        }
        let mut best = (INF, NONE);
        // Work budget bounds expanded states, never output length.
        for _ in 0..512 {
            let [Some(&Reverse((a, _))), Some(&Reverse((b, _)))] =
                queues.each_ref().map(|q| q.peek())
            else {
                break;
            };
            if a + b >= best.0 {
                break;
            }
            let side = usize::from(b < a);
            let Reverse((cost, i)) = queues[side].pop()?;
            if dist[side][&i].1 != cost {
                continue;
            }
            let n = &self.nodes[i];
            for &(j, w) in if side == 0 { &n.forward } else { &n.backward } {
                if self.suffix[j].1 == INF || self.prefix[j].1 == INF {
                    continue;
                }
                let to = if side == 0 { j } else { i };
                let step = match via {
                    Some(v) if self.nodes[to].pair.1 == v => w / 4 + 1,
                    Some(v) if self.support(to, v) > 0 => w * 3 / 4 + 1,
                    _ => w,
                };
                let next = cost + step;
                if next >= best.0 || dist[side].get(&j).is_some_and(|&(_, d)| d <= next) {
                    continue;
                }
                dist[side].insert(j, (i, next));
                queues[side].push(Reverse((next, j)));
                if let Some(&(_, other)) = dist[1 - side].get(&j) {
                    best = best.min((next + other, j));
                }
            }
        }
        let (cost, mid) = best;
        if mid == NONE {
            return None;
        }
        let mut seq = vec![];
        for (side, table) in dist.iter().enumerate() {
            let mut i = mid;
            let mut outer = false;
            let mut skip = side == 1;
            loop {
                if !skip && self.nodes[i].pair.1 >= FIRST_WORD {
                    seq.push(self.nodes[i].pair.1);
                }
                skip = false;
                let prior = if outer { NONE } else { table[&i].0 };
                outer |= prior == NONE;
                i = if prior != NONE {
                    prior
                } else if side == 0 {
                    self.prefix[i].0
                } else {
                    self.suffix[i].0
                };
                if i == NONE {
                    break;
                }
            }
            if side == 0 {
                seq.reverse();
            }
        }
        Some((cost, seq))
    }

    /// Every fourth word must have occurred after the first two of
    /// its window, including the boundaries. These are necessary counts,
    /// not evidence that the four words appeared contiguously.
    pub fn supported_windows(&self, words: &[String]) -> bool {
        let mut tokens = vec![START];
        for w in words {
            let Some(&t) = self.voice.ids.get(w) else {
                return false;
            };
            tokens.push(t);
        }
        tokens.push(QUESTION);
        tokens.windows(4).all(|w| {
            let pair = (w[0], w[1]);
            let count = |v: &Voice, p, t| {
                v.far
                    .get(&p)
                    .and_then(|f| f.next.get(&t))
                    .copied()
                    .unwrap_or(0)
            };
            count(self.voice, pair, w[3])
                > count(
                    self.fresh,
                    fresh_pair(self.fresh, self.voice, pair),
                    fresh_token(self.fresh, self.voice, w[3]),
                )
        })
    }

    /// Compare both endpoint orders. No fallback wording on a failed search.
    pub fn question(&self, path: &[String], guided: bool) -> Option<Vec<String>> {
        let [a, b, c] = path else { return None };
        let id = |word: &String| self.voice.ids.get(word).copied();
        let (a, c) = (id(a)?, id(c)?);
        if a == c {
            return None;
        }
        let via = if guided { Some(id(b)?) } else { None };
        let (_, tokens) = [(a, c), (c, a)]
            .into_iter()
            .filter_map(|(x, y)| self.connect(x, y, via))
            .min()?;
        Some(
            tokens
                .iter()
                .map(|&t| self.voice.words[t as usize].clone())
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tokens(text: &str) -> Vec<String> {
        text.trim_end_matches('?')
            .to_lowercase()
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }
    #[test]
    fn every_pair_order_respects_question_boundaries_and_fresh_counts() {
        for text in [
            "Could bright birds carry heavy stones across distant mountains before winter covers every valley beneath deep snow?",
            "Can musicians teach children music?",
            "Would rain damage flowers?",
            "Should students study?",
        ] {
            let words=tokens(text);
            let mut all=Voice::default();
            let mut fresh=Voice::default();
            // Token numbers differ across the two stores. The same words in
            // a statement must never donate question evidence.
            fresh.read("Other voices remain separate.");
            for _ in 0..28 {
                all.read(&format!("They considered {}.",words.join(" ")));
                all.read(text);
                fresh.read(text);
            }
            let empty=Voice::default();
            let index=Inquiry::new(&all,&empty);
            let held=Inquiry::new(&all,&fresh);
            assert!(index.supported_windows(&words));
            assert!(!held.supported_windows(&words));
            for x in &words{
                for y in &words{
                    let path=[x.clone(),words[1].clone(),y.clone()];
                    for guided in [false,true]{
                        let result=index.question(&path,guided);
                        assert_eq!(result.as_ref(),(x!=y).then_some(&words),"{path:?}");
                        assert!(held.question(&path,guided).is_none());
                    }
                }
            }
        }
    }

    #[test]
    fn crossover_at_an_observed_pair_needs_independent_context() {
        let mut v = Voice::default();
        let fresh = Voice::default();
        for _ in 0..35 {
            v.read("Can hawks follow the river?");
            v.read("Could children follow the teacher?");
            v.read("Birds can fly and children could learn.");
        }
        let index = Inquiry::new(&v, &fresh);
        let path = tokens("hawks river teacher");
        let crossover = index.question(&path, true).unwrap();
        assert_eq!(crossover, tokens("can hawks follow the teacher"));
        assert!(!index.supported_windows(&crossover));
        assert!(v.triplets(&crossover, &fresh).iter().all(|n| *n > 0));
        assert!(index
            .question(&tokens("hawks river unknown"), false)
            .is_none());
        assert!(index.question(&[], true).is_none());
    }
}
