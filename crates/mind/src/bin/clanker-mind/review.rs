//! Bounded, numeric observations of alternatives the mind did not choose.
//!
//! A participant's next measured turn completes the previous observation.
//! Only emotional coordinates and scores cross that boundary; text is never
//! retained here.

use std::collections::BTreeMap;

use clanker_dynamics::{receive, Params};
use clanker_mind::Reply;
use clanker_vadugwi::{Raw, Vadugwi};

const MAX_PEOPLE: usize = 64;
const MAX_ALTERNATIVES: usize = 24;
const MAX_READY: usize = 128;

#[derive(Default)]
pub(super) struct Reviews {
    pending: BTreeMap<String, Pending>,
    ready: Vec<Completed>,
    sequence: u64,
}

struct Pending {
    key: Option<String>,
    sequence: u64,
    speaker: Vadugwi,
    chosen_reading: Vadugwi,
    chosen_prediction: Vadugwi,
    chosen_worth: f64,
    alternatives: Vec<Alternative>,
}

#[derive(Clone, Copy)]
struct Alternative {
    index: usize,
    reading: Vadugwi,
    predicted: Vadugwi,
    worth: f64,
}

struct Completed {
    key: Option<String>,
    speaker: Vadugwi,
    chosen_reading: Vadugwi,
    chosen_worth: f64,
    alternatives: Vec<Alternative>,
    miss: f64,
    sequence: u64,
}

pub(super) struct Review {
    pub(super) key: Option<String>,
    pub(super) alternative: usize,
    pub(super) alternatives: usize,
    pub(super) miss: f64,
    pub(super) shift: f64,
    pub(super) margin: f64,
}

impl Reviews {
    /// Add the current reply and, when feedback is measured, complete the
    /// same participant's previous observation.
    pub(super) fn observe(&mut self, who: &str, reply: &Reply, measured: bool) {
        if let Some(previous) = self.pending.remove(who) {
            if measured && !previous.alternatives.is_empty() {
                let miss = distance(previous.chosen_prediction, reply.speaker);
                self.ready.push(Completed {
                    key: previous.key,
                    speaker: previous.speaker,
                    chosen_reading: previous.chosen_reading,
                    chosen_worth: previous.chosen_worth,
                    alternatives: previous.alternatives,
                    miss,
                    sequence: previous.sequence,
                });
                if self.ready.len() > MAX_READY {
                    let least = self
                        .ready
                        .iter()
                        .enumerate()
                        .min_by(|(_, a), (_, b)| {
                            a.miss
                                .total_cmp(&b.miss)
                                .then_with(|| b.sequence.cmp(&a.sequence))
                        })
                        .map(|(index, _)| index)
                        .unwrap_or(0);
                    self.ready.remove(least);
                }
            }
        }

        let Some(chosen) = reply.said.as_ref() else {
            return;
        };
        let mut alternatives: Vec<Alternative> = Vec::new();
        for (index, draft) in reply.drafts.iter().enumerate() {
            if same_prediction(draft.predicted, chosen.predicted) {
                continue;
            }
            if let Some(prior) = alternatives
                .iter_mut()
                .find(|p| same_prediction(p.predicted, draft.predicted))
            {
                if draft.worth() > prior.worth {
                    prior.index = index;
                    prior.worth = draft.worth();
                    prior.reading = draft.reading;
                }
                continue;
            }
            if alternatives.len() == MAX_ALTERNATIVES {
                break;
            }
            alternatives.push(Alternative {
                index,
                reading: draft.reading,
                predicted: draft.predicted,
                worth: draft.worth(),
            });
        }
        if alternatives.is_empty() {
            return;
        }

        if !self.pending.contains_key(who) && self.pending.len() == MAX_PEOPLE {
            if let Some(oldest) = self
                .pending
                .iter()
                .min_by_key(|(_, pending)| pending.sequence)
                .map(|(who, _)| who.clone())
            {
                self.pending.remove(&oldest);
            }
        }
        self.sequence = self.sequence.wrapping_add(1);
        self.pending.insert(
            who.to_owned(),
            Pending {
                key: None,
                sequence: self.sequence,
                speaker: reply.speaker,
                chosen_reading: chosen.reading,
                chosen_prediction: chosen.predicted,
                chosen_worth: chosen.worth(),
                alternatives,
            },
        );
    }

    pub(super) fn link(&mut self, who: &str, key: &str) {
        if let Some(p) = self.pending.get_mut(who) {
            p.key = Some(key.to_owned())
        }
    }

    /// Forget the pending observation for a participant.
    pub(super) fn clear(&mut self, who: &str) {
        self.pending.remove(who);
    }

    /// Consume the most surprising completed observation, replaying its
    /// chosen and alternative readings under the latest contagion estimate.
    pub(super) fn next(&mut self, contagion: Raw) -> Option<Review> {
        loop {
            let index = self
                .ready
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| {
                    a.miss
                        .total_cmp(&b.miss)
                        .then_with(|| b.sequence.cmp(&a.sequence))
                })
                .map(|(index, _)| index)?;
            let completed = self.ready.remove(index);
            let params = Params {
                contagion,
                ..Params::default()
            };
            let chosen_now = receive(completed.speaker, completed.chosen_reading, &params);
            let mut best: Option<(Vadugwi, f64, usize)> = None;
            let mut alternatives = 0;
            for alternative in completed.alternatives {
                let predicted = receive(completed.speaker, alternative.reading, &params);
                if same_prediction(predicted, chosen_now) {
                    continue;
                }
                alternatives += 1;
                if best.is_none_or(|(_, worth, _)| alternative.worth > worth) {
                    best = Some((predicted, alternative.worth, alternative.index));
                }
            }
            if let Some((other, other_worth, alternative)) = best {
                return Some(Review {
                    key: completed.key,
                    alternative,
                    alternatives,
                    miss: completed.miss,
                    shift: distance(other, chosen_now),
                    margin: completed.chosen_worth - other_worth,
                });
            }
        }
    }
}

fn same_prediction(a: Vadugwi, b: Vadugwi) -> bool {
    a.to_bytes() == b.to_bytes()
}

fn distance(a: Vadugwi, b: Vadugwi) -> f64 {
    let a = a.to_raw();
    let b = b.to_raw();
    (a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>() / 7.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use clanker_mind::Composed;
    use clanker_vadugwi::Reading;

    fn composed(text: &str, reading: Vadugwi, predicted: Vadugwi, worth: f64) -> Composed {
        Composed {
            text: text.to_owned(),
            reading,
            predicted,
            progress: 0.0,
            steers: 0.0,
            fit: 0.0,
            suits: 0.0,
            answers: worth,
            holds: 0.0,
            taught: 0.0,
            called: 0.0,
            worn: 0.0,
            recites: 0.0,
            attuned: 0.0,
            keeps: 0.0,
            agrees: 0.0,
            repeats: 0.0,
        }
    }

    fn reply(speaker: Vadugwi, drafts: Vec<Composed>, chosen: usize) -> Reply {
        Reply {
            said: drafts.get(chosen).cloned(),
            filled: None,
            drafts,
            recalled: Vec::new(),
            minded: Vec::new(),
            wanted: None,
            heard: Reading::from(Vadugwi::NEUTRAL),
            landed: Reading::from(Vadugwi::NEUTRAL),
            speaker,
            own: Vadugwi::NEUTRAL,
        }
    }

    #[test]
    fn measured_return_completes_numeric_review_once() {
        let calm = Vadugwi::from_raw(&[100.0; 7]);
        let warm = Vadugwi::from_raw(&[180.0; 7]);
        let chosen = composed("private chosen text", calm, calm, 2.0);
        let other = composed("private alternative text", warm, warm, 1.0);
        let expected = chosen.worth() - other.worth();
        let mut reviews = Reviews::default();
        reviews.observe("same", &reply(calm, vec![chosen, other], 0), false);
        reviews.link("same", "12345-90");
        reviews.observe("same", &reply(warm, Vec::new(), 0), true);

        let review = reviews.next([1.0; 7]).unwrap();
        assert_eq!(review.key.as_deref(), Some("12345-90"));
        assert_eq!(review.alternative, 1);
        assert_eq!(review.alternatives, 1);
        assert!(review.miss > 0.0);
        assert!(review.shift > 0.0);
        assert_eq!(review.margin, expected);
        assert!(reviews.next([1.0; 7]).is_none());
    }

    #[test]
    fn unmeasured_return_drops_old_observation_and_clearing_forgets() {
        let state = Vadugwi::from_raw(&[90.0; 7]);
        let other_state = Vadugwi::from_raw(&[180.0; 7]);
        let mut reviews = Reviews::default();
        let first = reply(
            state,
            vec![
                composed("a", state, state, 2.0),
                composed("b", other_state, other_state, 1.0),
            ],
            0,
        );
        reviews.observe("same", &first, false);
        reviews.observe("same", &reply(other_state, Vec::new(), 0), false);
        assert!(reviews.next([1.0; 7]).is_none());

        reviews.observe("same", &first, false);
        reviews.clear("same");
        reviews.observe("same", &reply(other_state, Vec::new(), 0), true);
        assert!(reviews.next([1.0; 7]).is_none());
    }

    #[test]
    fn strongest_different_alternative_and_largest_miss_are_prioritized() {
        let base = Vadugwi::from_raw(&[80.0; 7]);
        let near = Vadugwi::from_raw(&[100.0; 7]);
        let far = Vadugwi::from_raw(&[200.0; 7]);
        let mut reviews = Reviews::default();
        let one = reply(
            base,
            vec![
                composed("chosen", base, base, 3.0),
                composed("same prediction", near, base, 2.0),
                composed("far", far, far, 1.0),
                composed("weaker same prediction", near, near, 1.1),
                composed("stronger far", near, near, 2.5),
            ],
            0,
        );
        reviews.observe("one", &one, false);
        reviews.observe("one", &reply(far, Vec::new(), 0), true);

        let bigger_miss = reply(
            base,
            vec![
                composed("chosen", base, base, 4.0),
                composed("different", far, far, 1.0),
            ],
            0,
        );
        reviews.observe("two", &bigger_miss, false);
        reviews.observe(
            "two",
            &reply(Vadugwi::from_raw(&[255.0; 7]), Vec::new(), 0),
            true,
        );

        let first = reviews.next([1.0; 7]).unwrap();
        assert!(first.miss > 100.0);
        assert!(first.alternatives >= 1);
        let second = reviews.next([1.0; 7]).unwrap();
        assert_eq!(second.alternatives, 2);
        assert_eq!(second.margin, one.drafts[0].worth() - one.drafts[4].worth());
        assert!(reviews.next([1.0; 7]).is_none());
    }

    #[test]
    fn pending_people_and_ready_reviews_stay_bounded() {
        let base = Vadugwi::from_raw(&[80.0; 7]);
        let other = Vadugwi::from_raw(&[200.0; 7]);
        let draft = reply(
            base,
            vec![
                composed("chosen", base, base, 2.0),
                composed("other", other, other, 1.0),
            ],
            0,
        );
        let mut reviews = Reviews::default();
        for n in 0..(MAX_PEOPLE + MAX_READY + 4) {
            let who = format!("person-{n}");
            reviews.observe(&who, &draft, false);
            reviews.observe(&who, &reply(other, Vec::new(), 0), true);
        }
        assert!(reviews.pending.len() <= MAX_PEOPLE);
        assert!(reviews.ready.len() <= MAX_READY);
    }
}
