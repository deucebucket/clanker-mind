//! Transient attention between turns. Only observed weights supply evidence.
//! A cue is one word plus metadata. No generated wording returns to the cycle.
mod checkpoint;
use super::{Company, MemoryStore, Reflection};
use std::collections::VecDeque;
use std::time::Duration;

const CUES: usize = 16;
const QUIET: u64 = 60;
const NAP: u64 = 18;

/// Why the graph walk started at this word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    /// Sample different parts of settled memory.
    Explore,
    /// Continue from the last endpoint.
    Thread,
    /// Recently reinforced, already familiar word.
    Recent,
    /// Reconsider the middle word of an earlier association.
    Revisit,
}
impl Origin {
    /// Stable label for the public output journal.
    pub fn name(self) -> &'static str {
        match self {
            Self::Explore => "explore",
            Self::Thread => "thread",
            Self::Recent => "recent",
            Self::Revisit => "revisit",
        }
    }
}

#[derive(Default)]
/// A short-lived trail of individual cues. Reset it on a real conversation.
pub struct IdleCycle {
    public_trial: bool,
    tip: Option<(String, u64)>,
    bridges: VecDeque<(String, u64)>,
    visited: VecDeque<String>,
    last_dream: Option<String>,
}
/// Evidence for the output display only. No field is used to train the mind.
#[derive(Debug, PartialEq)]
pub struct IdleOutput {
    /// The actual walk and its generated words.
    pub thought: Reflection,
    /// How the first word was selected.
    pub origin: Origin,
    /// True during a quiet period of reduced graph work.
    pub dreaming: bool,
    /// Time of the specific earlier association supplying the cue, if any.
    pub prior_at: u64,
    /// Settled co-occurrences for the two path edges.
    pub links: [u32; 2],
    /// Settled observations of successive pairs of spoken words.
    pub orders: Vec<u32>,
    /// Settled counts of three consecutive words. Older logs lack these.
    pub triples: Option<Vec<u32>>,
}
impl IdleOutput {
    /// Local evidence only. This is not a test of meaning or truth.
    pub fn grounded(&self) -> bool {
        let words = &self.thought.fragment;
        words.len() >= 2
            && self.orders.len() + 1 == words.len()
            && self.orders.iter().all(|n| *n >= 2)
            && words.iter().any(|w| self.thought.path.contains(w))
    }
}
impl MemoryStore {
    /// Observed punctuation immediately following this final word pair.
    pub fn ending_count(&self, words: &[String]) -> u32 {
        self.all.voice.endings(words, &self.fresh.voice)
    }
    /// Count whether each three-word window occurs in settled evidence.
    pub fn supported_triplets(&self, words: &[String]) -> bool {
        words.len() >= 3 && !self.triplet_counts(words).contains(&0)
    }
    /// Frequency of each consecutive triple in settled word order.
    pub fn triplet_counts(&self, words: &[String]) -> Vec<u32> {
        self.all.voice.triplets(words, &self.fresh.voice)
    }
    /// Check the word adjacency evidence for a fragment, including a baseline.
    pub fn settled_chain(&self, words: &[String]) -> bool {
        self.all.voice.settled_chain(words, &self.fresh.voice)
    }
}

/// Offline only. Keep one confirmed graph from the exact generation loaded
/// by the store. The trial cannot settle, mutate or save that snapshot.
pub struct RouteTrial {
    store: MemoryStore,
    confirmed: Company,
    empty: Company,
}

enum Sampling {
    Mixed,
    NoRecent,
    PublicTrial,
}

impl RouteTrial {
    /// Read-only access for journal evidence and attention checkpoints.
    pub fn memory(&self) -> &MemoryStore {
        &self.store
    }

    /// Offline only. Each public simulation starts with a dedicated cycle.
    /// Switching between simulations discards the previous attention state.
    pub fn public_step(
        &self,
        cycle: &mut IdleCycle,
        tick: u64,
        at: u64,
        quiet: Duration,
    ) -> Option<IdleOutput> {
        cycle.step_graph(
            &self.store,
            tick,
            at,
            quiet,
            Sampling::PublicTrial,
            (&self.confirmed, &self.empty),
        )
    }

    /// Clone the graph before the fresh overlay is absorbed, once per trial.
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, super::OpenError> {
        let mut confirmed = Company::default();
        let store = MemoryStore::open_inner(path.as_ref(), Some(&mut confirmed))?;
        Ok(Self {
            store,
            confirmed,
            empty: Company::default(),
        })
    }

    /// Inject a disconnected or shared cue into the in-memory overlay only.
    pub fn observe(&mut self, text: &str) {
        self.store.follow_talk(&mut crate::Subject::default(), text);
    }

    /// Keep deliberate recent cues independent from the graph sampling rule.
    pub fn step(
        &self,
        cycle: &mut IdleCycle,
        tick: u64,
        quiet: Duration,
        recent: bool,
        isolated: bool,
    ) -> Option<IdleOutput> {
        let graph = if isolated {
            (&self.confirmed, &self.empty)
        } else {
            (&self.store.all.company, &self.store.fresh.company)
        };
        cycle.step_graph(
            &self.store,
            tick,
            tick * 3000,
            quiet,
            if recent {
                Sampling::Mixed
            } else {
                Sampling::NoRecent
            },
            graph,
        )
    }
}

impl IdleCycle {
    /// Length of one wake and nap cycle, for resuming the quiet clock.
    pub const PERIOD: Duration = Duration::from_secs(QUIET + NAP);

    /// The quiet clock is monotonic and measured from the last conversation.
    /// This schedules work only. It never prescribes words or modifies weights.
    pub fn dreaming(quiet: Duration) -> bool {
        quiet.as_secs() % Self::PERIOD.as_secs() >= QUIET
    }

    /// Inspect a single bounded graph slice. The timestamp identifies an
    /// output for display. The seed changes the sample, never the counts.
    pub fn step(
        &mut self,
        store: &MemoryStore,
        tick: u64,
        at: u64,
        quiet: Duration,
    ) -> Option<IdleOutput> {
        self.step_graph(
            store,
            tick,
            at,
            quiet,
            Sampling::Mixed,
            (&store.all.company, &store.fresh.company),
        )
    }

    /// Offline ablation. The regular cycle always permits a recent dream cue.
    fn step_graph(
        &mut self,
        store: &MemoryStore,
        tick: u64,
        at: u64,
        quiet: Duration,
        sampling: Sampling,
        (graph, fresh): (&Company, &Company),
    ) -> Option<IdleOutput> {
        // A private tip, visit or queued bridge must never seed the public
        // simulation, including after restoring an older handoff.
        let public_trial = matches!(sampling, Sampling::PublicTrial);
        if self.public_trial != public_trial {
            *self = Self {
                public_trial,
                ..Self::default()
            };
        }
        let dreaming = Self::dreaming(quiet);
        let (origin, seed, prior_at) = if dreaming {
            // Never consult a transcript or replay a previous fragment.
            self.tip = None;
            if let Some(word) = matches!(sampling, Sampling::Mixed)
                .then(|| store.all.company.dream_seed(&store.fresh.company, tick))
                .flatten()
                .filter(|w| self.last_dream.as_ref() != Some(w))
            {
                (Origin::Recent, word, 0)
            } else {
                let (word, time) = self.bridges.pop_front()?;
                (Origin::Revisit, word, time)
            }
        } else if let Some((word, time)) = self.tip.take() {
            (Origin::Thread, word, time)
        } else {
            (Origin::Explore, String::new(), 0)
        };
        if dreaming {
            self.last_dream = Some(seed.clone());
        }
        let (checked, inferred, strength, path) = if origin == Origin::Explore {
            graph.reflect(fresh, tick)
        } else {
            graph.reflect_from(fresh, tick.wrapping_mul(7919), &seed)
        };
        let [_, bridge, end] = path.as_slice() else {
            return None;
        };
        let links = graph.settled_links(&path, fresh);
        if links.contains(&0) {
            return None;
        }
        if !dreaming {
            // End a thread when it circles back. A different rotation will
            // start on the next check. Keep only individual word cues.
            if origin == Origin::Explore {
                self.visited.clear();
            }
            if self.visited.is_empty() {
                self.visited.push_back(path[0].clone());
            }
            if !self.visited.contains(end) && self.visited.len() < CUES {
                self.tip = Some((end.clone(), at));
                self.visited.push_back(end.clone());
            }
            if self.bridges.len() == CUES {
                self.bridges.pop_front();
            }
            self.bridges.push_back((bridge.clone(), at));
        }
        let voice = &store.all.voice;
        let mut fragment = match sampling {
            Sampling::PublicTrial => voice.reflect_span(&path, tick, &store.fresh.voice, None),
            _ => voice.reflect_grounded(&path, tick, &store.fresh.voice),
        };
        let mut orders = voice.settled_orders(&fragment, &store.fresh.voice);
        if fragment.len() < 2
            || fragment.len() > 7
            || orders.len() + 1 != fragment.len()
            || orders.iter().any(|n| *n < 2)
            || !fragment.iter().any(|w| path.contains(w))
        {
            fragment.clear();
            orders.clear();
        }
        Some(IdleOutput {
            triples: Some(store.triplet_counts(&fragment)),
            thought: Reflection {
                checked,
                inferred,
                strength,
                path,
                fragment,
            },
            origin,
            dreaming,
            prior_at,
            links,
            orders,
        })
    }
}

impl MemoryStore {
    /// Frozen question transition graph for offline idle experiments.
    pub fn idle_inquiry(&self) -> crate::Inquiry<'_> {
        crate::Inquiry::new(&self.all.voice, &self.fresh.voice)
    }

    /// Replay the deployed scoring rule on a supplied route without learning.
    pub fn idle_winner(&self, path: &[String], tick: u64) -> Vec<String> {
        self.all
            .voice
            .reflect_grounded(path, tick, &self.fresh.voice)
    }

    /// Token table length including reserved slots, for sampling controls.
    pub fn idle_slots(&self) -> usize {
        self.all.voice.idle_slots()
    }

    /// Change only the span used for sampling, holding the evidence fixed.
    pub fn span_control(&self, path: &[String], tick: u64, slots: usize) -> Vec<String> {
        self.all
            .voice
            .reflect_span(path, tick, &self.fresh.voice, Some(slots))
    }

    /// Offline trial. Rotate over the current word's settled followers.
    pub fn local_winner(&self, path: &[String], tick: u64) -> Vec<String> {
        self.all
            .voice
            .reflect_span(path, tick, &self.fresh.voice, None)
    }

    /// Counts only. Total, eligible, blocked despite 20 openings, blocked
    /// despite 20 openings plus inside uses, opening-only with zero uses.
    pub fn opening_audit(&self) -> [usize; 5] {
        self.all.voice.opening_audit(&self.fresh.voice)
    }

    /// Offline control using the same three seeds and learned stopping score.
    pub fn budget_winner(&self, path: &[String], tick: u64, budget: usize) -> Vec<String> {
        let voice = &self.all.voice;
        let fresh = &self.fresh.voice;
        let mut best = Vec::new();
        let mut high = f64::NEG_INFINITY;
        for salt in [0, 0x517c_c1b7_2722_0a95, 0x99b4_4da3_0739_aa53] {
            let mut words = voice.walk_budget(path, tick ^ salt, fresh, None, Some(budget));
            let score = voice.finish_idle(&mut words, fresh);
            if score.is_finite() && score > high {
                best = words;
                high = score;
            }
        }
        best
    }

    /// Compare exposure gates with the same local sampler. Bind the count
    /// vector to this snapshot so it cannot outlive a change in token order.
    pub fn position_trial(
        &self,
        openings: bool,
        budget: usize,
    ) -> impl Fn(&[String], u64) -> (Vec<String>, [Vec<String>; 3]) + '_ {
        let voice = &self.all.voice;
        let fresh = &self.fresh.voice;
        let counts = voice.trial_counts(fresh, openings);
        move |path, tick| {
            let mut best = Vec::new();
            let mut high = f64::NEG_INFINITY;
            let raw = [0, 0x517c_c1b7_2722_0a95, 0x99b4_4da3_0739_aa53].map(|salt| {
                let walk =
                    voice.walk_counts(path, tick ^ salt, fresh, None, Some(budget), Some(&counts));
                let mut words = walk.clone();
                let score = voice.finish_idle(&mut words, fresh);
                if score.is_finite() && score > high {
                    best = words;
                    high = score;
                }
                walk
            });
            (best, raw)
        }
    }

    /// Stress every token crossing the gate, even if a graph route never
    /// reaches it. Return aggregates only, never any fresh or generated words.
    pub fn probe_openings(&self, ticks: u64) -> [usize; 8] {
        let voice = &self.all.voice;
        let fresh = &self.fresh.voice;
        let before = voice.trial_counts(fresh, false);
        let after = voice.trial_counts(fresh, true);
        let control = self.position_trial(false, 4096);
        let trial = self.position_trial(true, 4096);
        let mut counts = [0; 8];
        for (i, word) in voice.words().iter().enumerate() {
            if before[i] >= 20 || after[i] < 20 {
                continue;
            }
            let path = std::slice::from_ref(word);
            let mut produced = false;
            counts[0] += 1;
            counts[1] += usize::from(word.bytes().all(|c| c.is_ascii_alphabetic()));
            for tick in 0..ticks {
                let seed = tick.wrapping_mul(0x9e37_79b9_7f4a_7c15);
                assert!(control(path, seed).0.is_empty());
                let (line, walks) = trial(path, seed);
                counts[2] += 1;
                counts[3] += usize::from(walks.iter().any(|v| !v.is_empty()));
                if line.is_empty() {
                    continue;
                }
                assert_eq!(line.first(), Some(word));
                assert!(self.settled_chain(&line) && self.ending_count(&line) >= 2);
                produced = true;
                counts[4] += 1;
                counts[5] += usize::from(self.supported_triplets(&line));
                let parse = self.parse(&line.join(" "));
                counts[6] += usize::from(parse.actor.is_some() && parse.action.is_some());
            }
            counts[7] += usize::from(produced);
        }
        counts
    }

    /// Inspect the three untrimmed walks for evaluation only.
    pub fn raw_idle_walks(&self, path: &[String], tick: u64, local: bool) -> [Vec<String>; 3] {
        let voice = &self.all.voice;
        let slots = (!local).then(|| voice.idle_slots());
        [0, 0x517c_c1b7_2722_0a95, 0x99b4_4da3_0739_aa53]
            .map(|salt| voice.idle_walk_span(path, tick ^ salt, &self.fresh.voice, slots))
    }

    /// Unranked development probes for the idle voice. Each pair contains
    /// the full sampled walk and the prefix selected by the learned ending.
    pub fn idle_probes(&self, path: &[String], tick: u64) -> [(Vec<String>, Vec<String>); 3] {
        let voice = &self.all.voice;
        let fresh = &self.fresh.voice;
        [0, 0x517c_c1b7_2722_0a95, 0x99b4_4da3_0739_aa53].map(|salt| {
            let walk = voice.idle_walk(path, tick ^ salt, fresh);
            let mut prefix = walk.clone();
            voice.finish_idle(&mut prefix, fresh);
            (walk, prefix)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn naps_follow_quiet_time_and_do_not_depend_on_viewer_count() {
        for cycle in 0..1200 {
            for (s, nap) in [(0, false), (59, false), (60, true), (77, true), (78, false)] {
                assert_eq!(
                    IdleCycle::dreaming(Duration::from_secs(cycle * 78 + s)),
                    nap
                );
            }
        }
    }
    #[test]
    fn quiet_without_any_learned_graph_is_silent() {
        let empty = MemoryStore {
            path: Default::default(),
            all: Default::default(),
            fresh: Default::default(),
            settled: 0,
            durable: false,
            accept_chat_examples: true,
        };
        let mut idle = IdleCycle::default();
        for t in 0..200 {
            assert!(idle.step(&empty, t, t, Duration::from_secs(t)).is_none());
        }
    }
}
