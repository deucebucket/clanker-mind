//! Synthetic, isolated trial of grammatical holder-role learning.
//!
//! The learner keeps only weighted links from an action word to a grammatical
//! role cue (`actor` or a phrase connector). It does not retain sentences,
//! token lists, or per-action code. Teaching labels are supplied only while
//! learning. All people and objects below are invented.
//!
//! Run from the workspace root with:
//! `cargo run -p clanker-mind --example relation_trial`
//!
//! Limitations: `for` stands in for an explicit recipient connector because
//! this parser treats `to` as an infinitive marker. The trial tests whether a
//! learned action-role link can select a holder already named in a sentence;
//! it does not establish that the same pattern applies to natural dialogue.

use clanker_memory::{tag, Kinds, Parsed};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
struct WordLinks {
    /// Individual action/role word links and their accumulated evidence.
    weights: BTreeMap<(String, String), u32>,
}

#[derive(Debug, PartialEq, Eq)]
struct Prediction {
    holder: String,
    weight: u32,
}

#[derive(Default)]
struct TrialWorld {
    /// Current holder only. No event sentence or token history is kept here.
    holders: BTreeMap<BTreeSet<String>, String>,
}

impl TrialWorld {
    fn apply(&mut self, links: &WordLinks, parsed: &Parsed) -> bool {
        let Some(object) = parsed
            .things
            .iter()
            .find(|phrase| phrase.via.is_none())
            .map(|phrase| phrase.words.iter().cloned().collect())
        else {
            return false;
        };
        let Some(prediction) = links.predict(parsed) else {
            return false;
        };
        self.holders.insert(object, prediction.holder);
        true
    }

    fn holder(&self, object: &str) -> Option<&str> {
        let cues: BTreeSet<_> = object.split_whitespace().map(str::to_owned).collect();
        self.holders.get(&cues).map(String::as_str)
    }
}

impl WordLinks {
    fn learn(&mut self, parsed: &Parsed, labelled_holder: &str) -> bool {
        self.change(parsed, labelled_holder, true)
    }

    /// Withdraw one labelled teaching instance. The caller supplies the
    /// parsed instance; no example text is retained by the learner.
    fn retract(&mut self, parsed: &Parsed, labelled_holder: &str) -> bool {
        self.change(parsed, labelled_holder, false)
    }

    fn change(&mut self, parsed: &Parsed, labelled_holder: &str, add: bool) -> bool {
        let Some(action) = parsed.action.as_ref() else {
            return false;
        };
        let role = if parsed.actor.as_deref() == Some(labelled_holder) {
            "actor".to_owned()
        } else {
            let Some(phrase) = parsed.things.iter().find(|phrase| {
                phrase.via.is_some()
                    && phrase
                        .words
                        .last()
                        .is_some_and(|word| word == labelled_holder)
            }) else {
                return false;
            };
            phrase.via.clone().unwrap()
        };
        let key = (action.clone(), role);
        if add {
            *self.weights.entry(key).or_default() += 1;
            true
        } else {
            let Some(weight) = self.weights.get_mut(&key) else {
                return false;
            };
            if *weight == 0 {
                return false;
            }
            *weight -= 1;
            let remove = *weight == 0;
            if remove {
                self.weights.remove(&key);
            }
            true
        }
    }

    fn predict(&self, parsed: &Parsed) -> Option<Prediction> {
        let action = parsed.action.as_ref()?;
        let mut candidates = Vec::new();
        if let Some(actor) = &parsed.actor {
            let weight = self
                .weights
                .get(&(action.clone(), "actor".to_owned()))
                .copied()
                .unwrap_or(0);
            if weight > 0 {
                candidates.push((actor.clone(), weight));
            }
        }
        for phrase in &parsed.things {
            let (Some(role), Some(holder)) = (&phrase.via, phrase.words.last()) else {
                continue;
            };
            let weight = self
                .weights
                .get(&(action.clone(), role.clone()))
                .copied()
                .unwrap_or(0);
            if weight > 0 {
                candidates.push((holder.clone(), weight));
            }
        }
        let best = candidates.iter().map(|(_, weight)| *weight).max()?;
        let mut winners = candidates.into_iter().filter(|(_, weight)| *weight == best);
        let (holder, weight) = winners.next()?;
        if winners.next().is_some() {
            return None;
        }
        Some(Prediction { holder, weight })
    }
}

struct Demo {
    text: &'static str,
    holder: &'static str,
}

fn teach_all(links: &mut WordLinks, kinds: &mut Kinds, demos: &[Demo]) -> usize {
    let mut taught = 0;
    for demo in demos {
        let parsed = tag(demo.text, kinds);
        kinds.learn(&parsed);
        taught += usize::from(links.learn(&parsed, demo.holder));
    }
    taught
}

fn parse(kinds: &Kinds, text: &str) -> Parsed {
    tag(text, kinds)
}

fn main() {
    let teaching = [
        Demo {
            text: "Mira sent the brass key for Oren.",
            holder: "oren",
        },
        Demo {
            text: "Nia sent the stone cup for Ezra.",
            holder: "ezra",
        },
        Demo {
            text: "Tavi sent the paper map for Lu.",
            holder: "lu",
        },
        Demo {
            text: "Dara sent the green token for Vesa.",
            holder: "vesa",
        },
        Demo {
            text: "Sela carried the silver coin.",
            holder: "sela",
        },
        Demo {
            text: "Oren carried the glass bowl.",
            holder: "oren",
        },
        Demo {
            text: "Kian carried the blue badge.",
            holder: "kian",
        },
        Demo {
            text: "Rhea carried the white cup.",
            holder: "rhea",
        },
    ];
    let mut links = WordLinks::default();
    let mut kinds = Kinds::default();
    let taught = teach_all(&mut links, &mut kinds, &teaching);
    assert_eq!(taught, teaching.len());
    println!("balanced complete teaching: {taught} examples, 4 recipient / 4 actor labels");
    println!(
        "stored evidence: {} distinct action/role word links; no sentence store",
        links.weights.len()
    );

    // New actors and objects, then the actor/recipient pair is reversed for
    // the same object. Labels below are evaluation only, never passed in.
    let held_out = [
        ("Mira sent the brass key for Oren.", "oren"),
        ("Oren sent the brass key for Mira.", "mira"),
        ("Rhea sent the amber key for Kian.", "kian"),
        ("Kian sent the copper cup for Rhea.", "rhea"),
        ("Uma carried the silver coin.", "uma"),
        ("Niko carried the paper map.", "niko"),
        ("Cora sent the green token for Vesa.", "vesa"),
        ("Vesa carried the glass bowl.", "vesa"),
        ("Uma sent the amber lantern for Zed.", "zed"),
        ("Zed sent the copper compass for Uma.", "uma"),
    ];
    let mut correct = 0;
    let mut wrong = 0;
    let mut abstained = 0;
    for (i, (text, expected)) in held_out.iter().enumerate() {
        if i == 2 {
            // A complete but unrelated turn is parsed, not taught.
            let before = links.weights.clone();
            let _intervening = parse(&kinds, "Tavi watered the garden.");
            assert_eq!(links.weights, before);
        }
        let actual = links.predict(&parse(&kinds, text));
        match actual {
            Some(prediction) if prediction.holder == *expected => correct += 1,
            Some(prediction) => {
                wrong += 1;
                println!(
                    "FAIL held-out: {text} expected {expected}, got {} (weight {})",
                    prediction.holder, prediction.weight
                );
            }
            None => {
                abstained += 1;
                println!("FAIL held-out: {text} expected {expected}, abstained");
            }
        }
    }
    let reversed = held_out[..2]
        .iter()
        .filter(|(text, expected)| {
            links
                .predict(&parse(&kinds, text))
                .is_some_and(|p| p.holder == *expected)
        })
        .count();
    let names: BTreeSet<_> = held_out
        .iter()
        .filter_map(|(text, _)| parse(&kinds, text).actor)
        .collect();
    let objects: BTreeSet<_> = held_out
        .iter()
        .filter_map(|(text, _)| {
            parse(&kinds, text)
                .things
                .first()
                .map(|p| p.words.join(" "))
        })
        .collect();
    println!(
        "held-out: correct={correct}/{} wrong={wrong} abstained={abstained}",
        held_out.len()
    );
    println!(
        "reversed pair: correct={reversed}/2; distinct actor names={}; distinct objects={}",
        names.len(),
        objects.len()
    );
    println!("unrelated intervening turns: evidence unchanged=1/1");

    // Apply ordered events to a tiny trial world and query its current state.
    // The world holds only current object/holder pairs; the learner above
    // still stores only weighted word links.
    let mut world = TrialWorld::default();
    let first_event = parse(&kinds, "Mira sent the brass key for Oren.");
    assert!(world.apply(&links, &first_event));
    let after_first = world.holder("brass key").map(str::to_owned);
    let unrelated = parse(&kinds, "Tavi watered the garden.");
    assert!(!world.apply(&links, &unrelated));
    let after_unrelated = world.holder("brass key").map(str::to_owned);
    let reversed_event = parse(&kinds, "Oren sent the brass key for Mira.");
    assert!(world.apply(&links, &reversed_event));
    let after_reverse = world.holder("brass key").map(str::to_owned);
    let changed = usize::from(
        after_first.as_deref() == Some("oren")
            && after_unrelated == after_first
            && after_reverse.as_deref() == Some("mira"),
    );
    println!(
        "ordered current-holder lookup for brass key: after first={after_first:?}, after unrelated={after_unrelated:?}, after reverse={after_reverse:?}; changed={changed}/1"
    );

    let to_sentence = parse(&kinds, "Mira sent the brass key to Oren.");
    let to_prediction = links.predict(&to_sentence);
    let to_miss = usize::from(to_prediction.as_ref().is_none_or(|p| p.holder != "oren"));
    println!(
        "transfer connector `to`: predicted={:?}, misses={to_miss}/1",
        to_prediction.map(|p| p.holder)
    );

    // An unseen action and a sentence with two equal connector referents must
    // abstain rather than invent a person.
    let mut abstained_cases = 0;
    for (case, text) in [
        ("unseen relation", "Mira shifted the brass key for Nia."),
        (
            "competing referents",
            "Mira sent the brass key for Oren for Nia.",
        ),
        ("unsupported actor role", "Mira sent the brass key."),
    ] {
        let prediction = links.predict(&parse(&kinds, text));
        abstained_cases += usize::from(prediction.is_none());
        println!(
            "{case}: {}",
            if prediction.is_none() {
                "abstained"
            } else {
                "FAIL predicted a holder"
            }
        );
    }
    assert_eq!(abstained_cases, 3);
    println!("unseen/competing/unsupported abstentions: {abstained_cases}/3");

    // The same generic link weights support evidence withdrawal. First a
    // recipient relation wins, opposite labelled evidence makes it ambiguous,
    // and retracting that evidence returns the link to its prior state.
    let mut revisable = WordLinks::default();
    for _ in 0..2 {
        let parsed = parse(&kinds, "Mira shifted the brass key for Oren.");
        assert!(revisable.learn(&parsed, "oren"));
    }
    let query = parse(&kinds, "Nia shifted the copper cup for Vesa.");
    let before = revisable.predict(&query).map(|p| p.holder);
    let counter = parse(&kinds, "Dara shifted the green token.");
    assert!(revisable.learn(&counter, "dara"));
    assert!(revisable.learn(&counter, "dara"));
    let after_conflict = revisable.predict(&query).map(|p| p.holder);
    assert_eq!(before.as_deref(), Some("vesa"));
    assert!(after_conflict.is_none());
    assert!(revisable.retract(&counter, "dara"));
    assert!(revisable.retract(&counter, "dara"));
    let after_retract = revisable.predict(&query).map(|p| p.holder);
    assert_eq!(after_retract.as_deref(), Some("vesa"));
    println!(
        "ambiguous/retracted evidence: before={before:?}, conflict_abstained={}, after_retract={after_retract:?}, withdrawals=2/2",
        after_conflict.is_none()
    );

    let malformed = parse(&kinds, "Mira watched the brass key.");
    let unsupported = links.predict(&malformed);
    println!(
        "unsupported action with named participants: {}",
        if unsupported.is_none() {
            "abstained"
        } else {
            "FAIL predicted a holder"
        }
    );
}
