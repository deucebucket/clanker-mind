//! A report describes the last attempt. A forecast is conditional on events
//! since that attempt. Only a reviewed outcome can supply a training label.
use super::*;
use clanker_memory::{boundary, Boundary, Part};

/// A conditional prediction in one chat. Every count is scoped to one task.
#[derive(Debug, PartialEq)]
pub struct Forecast {
    /// Result of the last actual attempt.
    pub observed: bool,
    /// Estimated probability of success on the next attempt.
    pub next: f64,
    /// Probability from the last observed state alone.
    pub baseline: f64,
    /// Share assigned to context by recent comparative prediction accuracy.
    pub context_trust: f64,
    /// Mixture of the previous-state and context forecasts.
    pub adapted: f64,
    /// Number of earlier transitions from the same observed state.
    pub transitions: u64,
    /// Matched context words and their prior failure/success counts.
    pub evidence: Vec<(String, [u64; 2])>,
    /// Total distinct context words since the last observation.
    pub clues: usize,
}
#[derive(Default)]
pub(super) struct Attempts {
    events: BTreeMap<String, Event>,
    reviewed: u64,
}
#[derive(Default)]
struct Event {
    last: Option<bool>,
    gain: f64,
    changes: BTreeSet<String>,
    from: [Statistics; 2],
}
#[derive(Default)]
struct Statistics {
    total: [u64; 2],
    unchanged: [u64; 2],
    words: BTreeMap<String, [u64; 2]>,
}
fn success([no, yes]: [u64; 2]) -> f64 {
    (yes as f64 + 1.) / ((no + yes) as f64 + 2.)
}
impl Event {
    fn observe(&mut self, outcome: bool) {
        if let Some(before) = self.forecast() {
            // Score before updating either set of counts. A change in the
            // environment should eventually outweigh older successes.
            let y = f64::from(outcome as u8);
            self.gain = 0.9 * self.gain + (y - before.baseline).powi(2) - (y - before.next).powi(2);
        }
        if let Some(previous) = self.last.replace(outcome) {
            let stats = &mut self.from[previous as usize];
            let index = outcome as usize;
            stats.total[index] += 1;
            if self.changes.is_empty() {
                stats.unchanged[index] += 1
            }
            for word in std::mem::take(&mut self.changes) {
                stats.words.entry(word).or_default()[index] += 1;
            }
        }
    }
    fn forecast(&self) -> Option<Forecast> {
        let observed = self.last?;
        let stats = &self.from[observed as usize];
        let mut evidence = Vec::new();
        let mut mass = 0.;
        let mut weighted = 0.;
        let mut counts = stats.total;
        if self.changes.is_empty() {
            counts = stats.unchanged
        }
        for w in &self.changes {
            if let Some(&pair) = stats.words.get(w) {
                let n = pair.iter().sum::<u64>() as f64;
                let weight = n / (n + 2.);
                weighted += weight * success(pair);
                mass += weight;
                evidence.push((w.clone(), pair));
            }
        }
        // A word repeated in one turn or mentioned again before the next
        // attempt is one clue. Correlated clues never multiply certainty.
        let next = if mass > 0. {
            weighted / mass
        } else {
            success(counts)
        };
        let baseline = success(stats.total);
        let context_trust = (2. * self.gain.max(0.)).tanh();
        Some(Forecast {
            baseline,
            context_trust,
            adapted: baseline + context_trust * (next - baseline),
            observed,
            next,
            transitions: stats.total.iter().sum(),
            evidence,
            clues: self.changes.len(),
        })
    }
}
impl Presence {
    /// Predict from past attempts without consuming evidence or teaching a fact.
    pub fn forecast(&self, topic: &str) -> Option<Forecast> {
        self.attempts.events.get(&topic.to_lowercase())?.forecast()
    }
}
impl<R: Reader> Mind<R> {
    /// Lab supervision after hearing an intact turn. The reviewer identifies
    /// the task and labels an actual result, or confirms the reported change
    /// with None. Speculation and drafts never call this method automatically.
    pub fn review_attempt(&self, chat: &mut Presence, topic: &str, outcome: Option<bool>) -> bool {
        if topic.is_empty() || !topic.chars().all(char::is_alphanumeric) {
            return false;
        }
        let Some(last) = chat.last.get(&chat.source) else {
            return false;
        };
        let turn = last.history.before(Vec::new()).count;
        if turn <= chat.attempts.reviewed
            || boundary(&last.text) != Boundary::Closed
            || last.text.contains('?')
            || !last.witnessed
        {
            return false;
        }
        let topic = topic.to_lowercase();
        let parsed = self.store.parse(&last.text);
        if parsed.question || !parsed.words.iter().any(|w| w.word == topic) {
            return false;
        }
        if let Some(value) = outcome {
            chat.attempts
                .events
                .entry(topic)
                .or_default()
                .observe(value);
        } else {
            let Some(event) = chat.attempts.events.get_mut(&topic) else {
                return false;
            };
            if parsed.words.iter().any(|w| {
                matches!(
                    w.part,
                    Part::Not | Part::Helper | Part::Asker | Part::Joiner
                ) || w.word.ends_with("n't")
            }) {
                return false;
            }
            let clues: BTreeSet<_> = parsed
                .words
                .into_iter()
                .filter(|w| {
                    w.word != topic
                        && matches!(
                            w.part,
                            Part::Thing | Part::Describer | Part::Action | Part::When
                        )
                })
                .map(|w| w.word)
                .collect();
            if clues.is_empty() {
                return false;
            }
            event.changes.extend(clues);
        }
        chat.attempts.reviewed = turn;
        true
    }
}

#[cfg(test)]
mod stress;
