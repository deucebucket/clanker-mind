//! Development-only numeric experience. No text, ordered word IDs or alternate
//! drafts are retained here. A repeated reading is never an identity key.
use crate::{Disposition, Reader};
use clanker_dynamics::{receive, Params};
use clanker_vadugwi::Vadugwi;
use std::io;

#[derive(Clone, Debug, PartialEq, Eq)]
/// One turn and its ordered sentence readings.
pub struct Stack {
    /// Independent reading of the entire text.
    pub whole: Vadugwi,
    /// In order. Bits 0,1,2,3 indicate stop, question, emphasis and ellipsis.
    /// Zero indicates an open tail. No punctuation is invented.
    pub parts: Vec<(Vadugwi, u8)>,
}

fn marks(part: &str) -> u8 {
    let ending = part.trim_end_matches(['"', '\'', '”', '’', ')', ']', '»']);
    let mut bits = if ending.ends_with("...") { 8 } else { 0 };
    for c in ending.chars().rev() {
        bits |= match c {
            '.' | '。' => 1,
            '?' | '？' => 2,
            '!' | '！' => 4,
            '…' => 8,
            _ => break,
        };
    }
    bits
}

fn distance(a: Vadugwi, b: Vadugwi) -> f64 {
    (a.distance_sq(b, &[1.; 7]) / 7.).sqrt()
}

impl Stack {
    /// Read each sentence without training on it.
    pub fn read(reader: &mut impl Reader, text: &str, whole: Vadugwi) -> io::Result<Self> {
        let mut parts = vec![];
        for part in clanker_memory::segments(text) {
            let felt = if part == text.trim() {
                whole
            } else {
                reader.read(part)?.felt
            };
            parts.push((felt, marks(part)));
        }
        Ok(Self { whole, parts })
    }

    /// Each position counts. Include unmatched parts on either side.
    pub fn difference(&self, other: &Self) -> f64 {
        let n = self.parts.len().max(other.parts.len());
        let mut sum = 0.;
        for i in 0..n {
            sum += match (self.parts.get(i), other.parts.get(i)) {
                (Some((x, a)), Some((y, b))) => distance(*x, *y) + if a != b { 16. } else { 0. },
                _ => 32.,
            };
        }
        (distance(self.whole, other.whole) + sum / n.max(1) as f64) / 2.
    }
}

#[derive(Clone, Debug)]
/// One actual exchange and an optional later observation.
pub struct Episode {
    /// Received turn.
    pub input: Stack,
    /// Only the answer selected for delivery.
    pub reply: Option<Stack>,
    /// State before receiving the turn, after rest.
    pub before: Vadugwi,
    /// State immediately after receiving the turn.
    pub after: Vadugwi,
    /// Next actual reading by the same speaker within the talk.
    pub observed: Option<Vadugwi>,
}
impl Episode {
    /// Record the exchange with no assumed outcome.
    pub fn new(input: Stack, reply: Option<Stack>, before: Vadugwi, after: Vadugwi) -> Self {
        Self {
            input,
            reply,
            before,
            after,
            observed: None,
        }
    }
    /// Root mean square change on the seven axes.
    pub fn impact(&self) -> f64 {
        distance(self.before, self.after)
    }
    /// Quiet memories still count. Salience confers no factual authority.
    pub fn salience(&self) -> f64 {
        1. + self.impact() / 255.
    }
}

#[derive(Default)]
/// Temporary observations for one participant.
pub struct Experience {
    episodes: Vec<Episode>,
    accumulated: [f64; 7],
    weight: f64,
}
impl Experience {
    /// Chronological numeric records.
    pub fn episodes(&self) -> &[Episode] {
        &self.episodes
    }

    /// Model this interaction from the mind's own resting disposition so the
    /// last visitor's mood cannot be assigned to this participant. This is
    /// associated feeling only, never blame, approval or a reputation score.
    pub fn observe(
        &mut self,
        mut episode: Episode,
        landed: Vadugwi,
        selfhood: Disposition,
        follows: bool,
    ) {
        if let Some(last) = self
            .episodes
            .last_mut()
            .filter(|e| follows && e.reply.is_some() && e.observed.is_none())
        {
            last.observed = Some(episode.input.whole);
        }
        episode.observed = None;
        let params = Params::default().with_outlook(selfhood.outlook);
        let impression = receive(selfhood.baseline, landed, &params);
        let w = 1. + distance(selfhood.baseline, impression) / 255.;
        for (sum, value) in self.accumulated.iter_mut().zip(impression.to_raw()) {
            *sum += w * value;
        }
        self.weight += w;
        self.episodes.push(episode);
    }
    /// Associated feeling weighted by response from the resting disposition.
    pub fn impression(&self) -> Option<Vadugwi> {
        (self.weight > 0.).then(|| Vadugwi::from_raw(&self.accumulated.map(|x| x / self.weight)))
    }

    /// Compare the whole current stack and proposed reply with every actual
    /// answered exchange. Predict only a later reading, never approval.
    pub fn forecast(&self, input: &Stack, reply: &Stack, prior: Vadugwi) -> (Vadugwi, usize) {
        let mut sum = prior.to_raw();
        let mut mass = 1.;
        let mut n = 0;
        for past in &self.episodes {
            let (Some(said), Some(later)) = (&past.reply, past.observed) else {
                continue;
            };
            let d = input.difference(&past.input) + reply.difference(said);
            let w = past.salience() * (-d / 24.).exp();
            for (s, v) in sum.iter_mut().zip(later.to_raw()) {
                *s += w * v;
            }
            mass += w;
            n += 1;
        }
        (Vadugwi::from_raw(&sum.map(|v| v / mass)), n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(x: u8) -> Vadugwi {
        Vadugwi {
            v: x,
            ..Vadugwi::NEUTRAL
        }
    }
    fn stack(x: u8) -> Stack {
        Stack {
            whole: v(x),
            parts: vec![(v(x), 1)],
        }
    }
    fn row(x: u8) -> Episode {
        Episode::new(stack(x), Some(stack(136)), v(128), v(x))
    }
    #[test]
    fn stack_is_ordered_and_open_tails_survive() {
        assert_eq!(
            [
                marks("word."),
                marks("“word?!”"),
                marks("word..."),
                marks("word")
            ],
            [1, 6, 9, 0]
        );
        let mut a = stack(128);
        a.parts.extend((0..511).map(|i| (v(i as u8), 2)));
        let mut b = a.clone();
        assert_eq!(a.difference(&b), 0.);
        b.parts.swap(510, 511);
        assert!(a.difference(&b) > 0.);
        b.parts.pop();
        assert!(a.difference(&b) > 0.);
        assert_eq!(a.difference(&b), b.difference(&a));
    }
    #[test]
    fn forecast_changes_only_after_observation_and_uses_both_sides() {
        let mut book = Experience::default();
        book.observe(row(40), v(40), Disposition::EVEN, false);
        assert_eq!(book.forecast(&stack(40), &stack(136), v(128)), (v(128), 0));
        book.observe(row(215), v(215), Disposition::EVEN, true);
        let (near, n) = book.forecast(&stack(40), &stack(136), v(128));
        assert_eq!(n, 1);
        assert!(near.v > book.forecast(&stack(200), &stack(136), v(128)).0.v);
        assert!(near.v > book.forecast(&stack(40), &stack(12), v(128)).0.v);
        book.observe(row(2), v(2), Disposition::EVEN, false);
        assert!(book.episodes()[1].observed.is_none());
        assert!(row(2).salience() > row(128).salience());
    }
    #[test]
    fn outlook_and_new_evidence_change_association_without_borrowing_global_mood() {
        let mut a = Experience::default();
        let mut b = Experience::default();
        let mut c = Experience::default();
        assert!(a.impression().is_none());
        a.observe(row(20), v(20), Disposition::HALF_FULL, false);
        b.observe(row(20), v(20), Disposition::HALF_EMPTY, false);
        c.observe(row(210), v(20), Disposition::HALF_FULL, false);
        assert_ne!(a.impression(), b.impression());
        assert_eq!(a.impression(), c.impression());
        let first = a.impression().unwrap();
        for _ in 0..40 {
            a.observe(row(230), v(230), Disposition::HALF_FULL, true);
        }
        assert!(a.impression().unwrap().v > first.v);
    }
}
