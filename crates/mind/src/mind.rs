#[cfg(feature = "experimental-presence")]
pub mod acts;
#[cfg(feature = "experimental-presence")]
mod presence;
#[cfg(feature = "experimental-presence")]
pub use presence::{Forecast, Presence};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use clanker_dynamics::{express, receive, solve, ContagionEstimator, Params, Reach};
use clanker_memory::{Cue, Fluency, Marked, MemoryStore, OpenError, Recalled, Subject};
use clanker_vadugwi::{Raw, Reading, Vadugwi};

use crate::saved::{self, Person, Saved};
use crate::{read_all, Disposition, Reader};

/// How much squared drive the default contagion shares are worth before
/// observed turns outweigh them.
const PRIOR_WEIGHT: f64 = 20_000.0;
/// Share of the way back to its baseline the mind's mood drifts before each
/// thing it hears: without it a temperament would only be a rate, not a place.
const REST: f64 = 0.2;
/// Words of the subject that are shown.
const IN_SUBJECT: usize = 8;
/// Replies put together and read before one is chosen.
const DRAFTS: usize = 24;
// What drafts are chosen by was fitted on 1,171 blind comparisons with an
// older voice, and then between good replies to everyday remarks and good
// replies to feelings, on sets that no final test uses.

/// How much it counts that the whole of a draft answers what was said.
const ANSWERS: f64 = 0.64;
/// How much it counts that a draft holds together at its weakest join. It
/// tells the mind's own sentences from recited ones, and not good from bad.
const HOLDS: f64 = 0.13;
/// How much it counts how replies with a draft's words and joins went over,
/// whatever they answered. More of this and it hides behind what does after
/// anything: "Really?", "Why do you think that?"
const TAUGHT: f64 = 0.2;
/// How much it counts that a draft keeps to what the talk is about.
const KEEPS: f64 = 3.0;
/// What it costs a draft to have just been said to the same person.
const REPEATS: f64 = -2.0;
/// How much of that is left with each reply since.
const STALE: f64 = 0.85;
/// Freshness below which a reply is as good as never said.
const FORGOTTEN: f64 = 0.1;
/// How much it counts how its words went over after the words of the remark.
const CALLED: f64 = 1.0;
/// How much it counts that the other drafts say what a draft says.
const AGREES: f64 = 3.0;
/// How much it counts that a draft is worn.
const WORN: f64 = -0.2;
/// How much it counts that a draft is recited and not put together. What the
/// drafts agree on is often a line heard before, word for word.
const RECITES: f64 = -4.0;
/// How much it counts that the words of a draft suit the feeling of the
/// remark, by the feelings they have answered before.
const ATTUNED: f64 = 1.5;
/// How much it counts that a draft says more, by the logarithm of its words.
/// Most of what is weighed is an average, so without this a mind that has
/// been corrected learns to say next to nothing.
const SAYS: f64 = 0.03;
/// How much each sentence after the first counts: one good thought is
/// oftener spoiled than helped by another.
const MORE: f64 = -0.1;
/// How much the first round over a tutor's lessons changes. Each later round
/// changes less.
const LESSON: f64 = 0.5;
/// How much of that goes to how long the replies were.
const LENGTH: f64 = 0.2;
/// How much it still counts, among finished drafts, how likely a draft was to
/// be put together.
const FIT: f64 = 0.13;
/// How much it counts that a draft leaves someone who is off level nearer the
/// aim, per hundred points nearer. In 143,857 three-turn runs of real
/// conversation people were better after a warmer reply. On 2,000 remarks the
/// words with both of these pick the real reply out of ten 51% of the time,
/// against 52% by words alone: the price of steering.
const STEER: f64 = 0.32;
/// How far off level, in points, counts as needing all the help there is.
const NEED: f64 = 100.0;
/// Words brought to mind for a reply.
#[cfg(not(feature = "experimental-deliberation"))]
const IN_MIND: usize = 12;
#[cfg(feature = "experimental-deliberation")]
const IN_MIND: usize = usize::MAX;
/// Intent is left out when asking how close a listener is to baseline.
const FEELING: Raw = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0];

/// A reply the mind put together, and what it expects of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Composed {
    /// The reply.
    pub text: String,
    /// How it reads.
    pub reading: Vadugwi,
    /// Where the listener is predicted to land on hearing it.
    pub predicted: Vadugwi,
    /// Fraction of the listener's distance to baseline it is predicted to
    /// close.
    pub progress: f64,
    /// How much nearer the aim it leaves the listener, in hundreds of
    /// points, if it carries over halfway. Someone at level needs no moving,
    /// so this counts in proportion to how far off level they are.
    pub steers: f64,
    /// How well its words follow one another and answer what was said.
    pub fit: f64,
    /// How well its feeling suits the feeling of what was said, going by how
    /// people answer each other.
    pub suits: f64,
    /// How well the whole of it answers what was said, by its words.
    pub answers: f64,
    /// How well it holds together, by the least likely join in it.
    pub holds: f64,
    /// How replies with its words and joins went over before.
    pub taught: f64,
    /// The same of its words after these words of what was said.
    pub called: f64,
    /// How worn it is: how often it would have come up by itself.
    pub worn: f64,
    /// How far it is recited and not put together, from 0 to 1.
    pub recites: f64,
    /// How well its words suit the feeling of what was said, by the feelings
    /// they have answered before.
    pub attuned: f64,
    /// How well it keeps to what the talk is about.
    pub keeps: f64,
    /// How much of what it says the other drafts say too: the share of words
    /// it has in common with each, on average.
    pub agrees: f64,
    /// How freshly it said the very same to them: 1 when just said.
    pub repeats: f64,
}

/// A remark and several replies to it, marked by a tutor.
#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    /// What was said.
    pub remark: String,
    /// The replies.
    pub drafts: Vec<Marked>,
}

fn sentences(text: &str) -> f64 {
    let ends = |w: &&str| w.ends_with(['.', '?', '!']);
    text.split_whitespace().filter(ends).count().max(1) as f64
}

/// How much each of several drafts has in common with the others.
fn agree(drafts: &[Composed]) -> Vec<f64> {
    let words = |text: &str| -> BTreeSet<String> {
        let bare = |w: &str| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        };
        let words = text.split_whitespace().map(bare);
        words.filter(|w| !w.is_empty()).collect()
    };
    let said: Vec<_> = drafts.iter().map(|d| words(&d.text)).collect();
    let alike = |a: &BTreeSet<String>, b: &BTreeSet<String>| {
        let size = (a.len() * b.len()) as f64;
        a.intersection(b).count() as f64 / size.sqrt().max(1.0)
    };
    let others = drafts.len().saturating_sub(1).max(1) as f64;
    let shared = |n: usize| {
        let rest = said.iter().enumerate().filter(|&(m, _)| m != n);
        rest.map(|(_, b)| alike(&said[n], b)).sum::<f64>() / others
    };
    (0..drafts.len()).map(shared).collect()
}

fn says(text: &str) -> f64 {
    (text.split_whitespace().count() as f64).ln_1p()
}

impl Lesson {
    /// Read lessons: a remark on a line of its own, then each reply on a
    /// line that opens with `*` if it was among the best, `+` if it was good
    /// or `-` if not, with any words that were wrong after a tab, and an empty
    /// line at the end.
    pub fn parse(text: &str) -> Vec<Self> {
        crate::training::lessons(text)
    }
}

impl Composed {
    /// The signed parts of the choice, in the order they are added.
    pub fn contributions(&self) -> [(&'static str, f64); 14] {
        [
            ("answers", ANSWERS * self.answers),
            ("holds", HOLDS * self.holds),
            ("steers", STEER * self.steers),
            ("fit", FIT * self.fit),
            ("taught", TAUGHT * self.taught),
            ("called", CALLED * self.called),
            ("worn", WORN * self.worn),
            ("recites", RECITES * self.recites),
            ("attuned", ATTUNED * self.attuned),
            ("keeps", KEEPS * self.keeps),
            ("agrees", AGREES * self.agrees),
            ("repeats", REPEATS * self.repeats),
            ("length", SAYS * says(&self.text)),
            ("more", MORE * (sentences(&self.text) - 1.0)),
        ]
    }

    /// What the mind chooses by: how the whole of it answers, how its
    /// feeling suits, and where it leaves the listener.
    pub fn worth(&self) -> f64 {
        let mut parts = self.contributions().into_iter().map(|(_, value)| value);
        let first = parts.next().expect("there are worth components");
        parts.fold(first, |sum, value| sum + value)
    }
}

/// What the mind made of one thing said to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    /// What it says back. `None` when it has learned no way to answer.
    pub said: Option<Composed>,
    /// The thing it was asked for, when `said` fills the place a question
    /// left open with something the mind knows.
    pub filled: Option<String>,
    /// Every reply it considered, in the order composed.
    pub drafts: Vec<Composed>,
    /// The words that came to mind, strongest first.
    pub recalled: Vec<Recalled>,
    /// What the talk is about: words with their share of it, largest first.
    pub minded: Vec<(String, f64)>,
    /// The reading the ideal reply would have. `None` when composing is off.
    pub wanted: Option<Vadugwi>,
    /// What was made of the remark: its feeling, and each word's class.
    pub heard: Reading,
    /// How it landed on the mind, to whom "you" is itself.
    pub landed: Reading,
    /// The speaker's tracked state after saying it.
    pub speaker: Vadugwi,
    /// The mind's own state after hearing it.
    pub own: Vadugwi,
}

/// Whose line it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The mind's own.
    Mind,
    /// The other person's.
    Them,
}

/// The last exchange with someone: held while they talk, never written.
#[cfg_attr(feature = "experimental-presence", derive(Clone))]
struct Last {
    history: crate::history::History,
    /// What they said.
    text: String,
    /// What the mind answered, and how that read.
    told: Option<(String, Vadugwi)>,
    /// What the talk is about.
    subject: Subject,
    /// The same, from what the mind heard and said itself and not from what
    /// it was told had been said. Only this is learned from.
    seen: Subject,
    /// What it said to them of late, and how freshly: 1 when just said.
    lately: BTreeMap<String, f64>,
    #[cfg(feature = "experimental-presence")]
    exchange: acts::Exchange,
    /// Whether the mind was there. What it was only told of is not learned
    /// from: it cannot know that those were its own words.
    witnessed: bool,
}

/// A mind with a memory, a temperament and a growing sense of how its words
/// land.
pub struct Mind<R: Reader> {
    reader: R,
    store: MemoryStore,
    state_path: PathBuf,
    durable: bool,
    disposition: Disposition,
    /// How the mind's own state moves: the default physics under its outlook.
    own_params: Params,
    /// How listeners move: the default physics with learned contagion.
    listener_params: Params,
    estimator: ContagionEstimator,
    own: Vadugwi,
    people: BTreeMap<String, Person>,
    last: BTreeMap<String, Last>,
    composing: bool,
    #[cfg(feature = "experimental-deliberation")]
    experiences: BTreeMap<String, crate::experiences::Experience>,
}

impl<R: Reader> Mind<R> {
    /// What reads sentences for this mind.
    pub fn reader(&self) -> &R {
        &self.reader
    }

    /// Open the mind whose memories live at `store_path`, creating it if
    /// absent. Its mood, the people it knows and what it has learned are
    /// kept beside the store in a file with the extension `mind`.
    ///
    /// With `durable` every turn reaches the device before `hear` returns.
    /// Without it, call [`Mind::close`] to be sure of that.
    pub fn open(
        store_path: impl AsRef<Path>,
        reader: R,
        disposition: Disposition,
        durable: bool,
    ) -> Result<Self, OpenError> {
        let mut store = MemoryStore::open(store_path.as_ref())?;
        store.flush_each_write(durable);
        let state_path = store_path.as_ref().with_extension("mind");
        let saved = saved::load(&state_path)?.unwrap_or(Saved {
            own: disposition.baseline,
            estimator: ContagionEstimator::new(),
            people: BTreeMap::new(),
        });
        let mut mind = Self {
            reader,
            store,
            state_path,
            durable,
            disposition,
            own_params: Params::default().with_outlook(disposition.outlook),
            listener_params: Params::default(),
            estimator: saved.estimator,
            own: saved.own,
            people: saved.people,
            last: BTreeMap::new(),
            composing: true,
            #[cfg(feature = "experimental-deliberation")]
            experiences: BTreeMap::new(),
        };
        mind.relearn();
        Ok(mind)
    }

    /// Web input has no trusted review of sentence completeness.
    pub fn exclude_chat_examples(&mut self) {
        self.store.exclude_chat_examples();
    }

    /// Whether it answers (on by default). Reading every draft is the slow
    /// part of a turn, so listening alone is much faster.
    pub fn compose_replies(&mut self, on: bool) {
        self.composing = on;
    }

    /// Weigh recalled words into drafts without changing what the mind has
    /// learned. This uses the same candidate and scoring path as a reply.
    pub fn weigh_recalled(
        &mut self,
        cue: &Cue<'_>,
        recalled: &[Recalled],
    ) -> io::Result<Vec<Composed>> {
        let mut drafts = Vec::new();
        let proposals = self.store.speak(cue, recalled, DRAFTS);
        #[cfg(feature = "experimental-deliberation")]
        let proposals = {
            let other = self.store.reconsider(cue, recalled, &proposals, DRAFTS);
            let mut distinct = BTreeSet::new();
            proposals
                .into_iter()
                .chain(other)
                .filter(|(_, text)| distinct.insert(text.clone()))
                .collect::<Vec<_>>()
        };
        for (fit, text) in proposals {
            drafts.push(self.weighed(cue.state, cue, fit, text)?);
        }
        #[cfg(feature = "experimental-presence")]
        for (fit, text) in self.store.report_challengers(cue, recalled) {
            if !drafts.iter().any(|d| d.text.eq_ignore_ascii_case(&text)) {
                drafts.push(self.weighed(cue.state, cue, fit, text)?);
            }
        }
        #[cfg(feature = "experimental-presence")]
        if let Some(actor) = self.store.reported_actor(cue.text) {
            if !drafts.iter().any(|d| d.text.eq_ignore_ascii_case(&actor)) {
                // A projected value has no learned sequence proposal score.
                drafts.push(self.weighed(cue.state, cue, 0.0, actor)?);
            }
        }
        #[cfg(feature = "experimental-presence")]
        if let Some((term, _, _)) = self.store.reviewed_name(cue.text) {
            if !drafts.iter().any(|d| d.text.eq_ignore_ascii_case(term)) {
                let mut suggestion = self.weighed(cue.state, cue, 0.0, term.to_owned())?;
                let (support, cohesion) = self.store.naming_support(cue.text);
                suggestion.answers += support;
                if let Some(value) = cohesion {
                    suggestion.holds = value;
                }
                drafts.push(suggestion);
            }
        }
        #[cfg(feature = "experimental-presence")]
        if let Some((word, support, cohesion)) = self.store.argument_proposal(cue.text) {
            if !drafts.iter().any(|d| d.text.eq_ignore_ascii_case(&word)) {
                let mut suggestion = self.weighed(cue.state, cue, 0.0, word)?;
                suggestion.answers += support;
                if let Some(value) = cohesion {
                    suggestion.holds = value;
                }
                drafts.push(suggestion);
            }
        }
        for (agrees, draft) in agree(&drafts).into_iter().zip(&mut drafts) {
            draft.agrees = agrees;
        }
        Ok(drafts)
    }

    /// Know something about itself from the start: its name, say.
    pub fn know_self(&mut self, thing: &str, value: &str) -> io::Result<()> {
        self.store.know_self(thing, value)
    }

    /// Change how its voice weighs what it has counted.
    pub fn set_fluency(&mut self, fluency: Fluency) {
        self.store.set_fluency(fluency);
    }

    /// Its temperament.
    pub fn disposition(&self) -> Disposition {
        self.disposition
    }

    /// The words it holds.
    pub fn memory(&self) -> &MemoryStore {
        &self.store
    }

    /// The mind's own current state.
    pub fn own(&self) -> Vadugwi {
        self.own
    }

    /// Experimental observations of actual interactions only.
    #[cfg(feature = "experimental-deliberation")]
    pub fn experiences(&self, who: &str) -> Option<&crate::experiences::Experience> {
        self.experiences.get(who)
    }

    /// The tracked state of someone it has heard from.
    pub fn state_of(&self, who: &str) -> Option<Vadugwi> {
        self.people.get(who).map(|p| p.state)
    }

    /// Per axis, how much of what the mind says carries over to a listener,
    /// as learned so far.
    pub fn learned_contagion(&self) -> Raw {
        self.listener_params.contagion
    }

    /// How many answered turns the learning rests on.
    pub fn turns_learned_from(&self) -> u64 {
        self.estimator.turns()
    }

    /// `who` said `text`.
    ///
    /// The mind reads it, learns how its last answer landed, works out what
    /// is being asked, puts replies together from the words it has weights
    /// for, and says the one that hangs together and whose feeling best
    /// suits the feeling of the remark. Then it learns from the remark
    /// and lets it go.
    pub fn hear(&mut self, who: &str, text: &str) -> io::Result<Reply> {
        self.hear_observed(who, text, |_| {})
    }

    /// Hear one remark while reporting the start of each real processing
    /// phase. The observer receives phase names only, never content.
    pub fn hear_observed(
        &mut self,
        who: &str,
        text: &str,
        mut observe: impl FnMut(&'static str),
    ) -> io::Result<Reply> {
        observe("read");
        let heard = self.reader.read(text)?;
        // The reader treats tightly joined dashes as part of one word.
        // Reclassify the whole turn with visible clause separators for
        // report evidence only. Keep the original seven axes and trace.
        #[cfg(feature = "experimental-presence")]
        let lexical = if self.store.trial_report_reading() && text.contains(['—', '–', ';']) {
            let spaced = text.replace(['—', '–'], " — ").replace(';', " ; ");
            Some(Reading {
                felt: heard.felt,
                words: self.reader.read(&spaced)?.words,
            })
        } else {
            None
        };
        #[cfg(feature = "experimental-deliberation")]
        let intake = crate::experiences::Stack::read(&mut self.reader, text, heard.felt)?;
        observe("state");
        let known = self.people.get(who).copied();
        let before = known.map_or(Vadugwi::NEUTRAL, |p| p.state);
        let speaker = express(before, heard.felt, &self.listener_params);
        let last = self.last.remove(who);
        let mut history = last.as_ref().map(|l| l.history.clone()).unwrap_or_default();
        history.push(heard.felt);

        #[cfg(feature = "experimental-presence")]
        let frozen = self.store.weights_frozen();
        #[cfg(not(feature = "experimental-presence"))]
        let frozen = false;
        if let (Some((_, told)), Some(prior)) = (
            last.as_ref()
                .filter(|l| l.witnessed && !frozen)
                .and_then(|l| l.told.as_ref()),
            known,
        ) {
            // Raw readings on both sides: the smoothed state lags, and a
            // lagging observation would teach the mind that its words
            // barely matter.
            self.estimator
                .observe(prior.last_heard, *told, heard.felt, &Params::default());
            self.relearn();
        }
        let landed = self.reader.lands(text)?;
        let rested = self.rested();
        self.own = receive(rested, landed.felt, &self.own_params);
        self.people.insert(
            who.to_owned(),
            Person {
                state: speaker,
                last_heard: heard.felt,
            },
        );

        let target = self.aim(speaker);
        let earlier = last.as_ref().and_then(|l| l.told.as_ref());
        let mut subject = last.as_ref().map(|l| l.subject.clone()).unwrap_or_default();
        let mut seen = last.as_ref().map(|l| l.seen.clone()).unwrap_or_default();
        observe("topic");
        self.store.follow_talk(&mut seen, text);
        #[cfg(not(feature = "experimental-deliberation"))]
        subject.hear(text);
        #[cfg(feature = "experimental-deliberation")]
        subject.hear_whole(text);
        let cue = Cue {
            text,
            subject: &subject,
            felt: heard.felt,
            earlier: earlier.map(|(said, _)| said.as_str()),
            state: speaker,
            target,
        };
        observe("recall");
        let limit = IN_MIND;
        #[cfg(feature = "experimental-presence")]
        let limit = if self.store.is_local() {
            usize::MAX
        } else {
            limit
        };
        let recalled = self.store.recall(who, &cue, limit, &self.listener_params);
        let mut drafts = Vec::new();
        let mut filled = None;
        let mut wanted = None;
        if self.composing {
            observe("facts");
            let best = solve(
                speaker,
                target,
                &FEELING,
                &Reach::ENGINE,
                &self.listener_params,
            );
            wanted = Some(best.message);
            // Something asked for and known is the answer, however it lands.
            if let Some(answer) = self.store.fill(who, text) {
                drafts.push(self.draft(speaker, heard.felt, 0.0, answer.text)?);
                filled = Some(answer.thing);
            } else {
                observe("draft");
                drafts = self.weigh_recalled(&cue, &recalled)?;
            }
        }
        observe("score");
        let mut lately = last.as_ref().map(|l| l.lately.clone()).unwrap_or_default();
        #[cfg(feature = "experimental-presence")]
        let mut exchange = last.as_ref().map(|l| l.exchange).unwrap_or_default();
        #[cfg(feature = "experimental-presence")]
        if self.store.tracking_answers() {
            exchange.hear(&self.store, text);
        }
        #[cfg(feature = "experimental-presence")]
        if filled.is_none() && self.store.competing_answers() {
            let mut existing = drafts
                .iter()
                .map(|d| d.text.to_lowercase())
                .collect::<BTreeSet<_>>();
            let answers = drafts
                .iter()
                .filter_map(|draft| exchange.complete_answer(&self.store, &draft.text))
                .filter(|a| existing.insert(a.to_lowercase()))
                .map(str::to_owned)
                .collect::<Vec<_>>();
            let count = drafts.len();
            for answer in answers {
                if let Some(fit) = self.store.answer_fit(&cue, &recalled, &answer) {
                    drafts.push(self.weighed(cue.state, &cue, fit, answer)?);
                }
            }
            if drafts.len() != count {
                for (agrees, draft) in agree(&drafts).into_iter().zip(&mut drafts) {
                    draft.agrees = agrees;
                }
            }
        }
        if filled.is_none() {
            for draft in &mut drafts {
                draft.repeats = lately.get(&draft.text).copied().unwrap_or(0.0);
                #[cfg(feature = "experimental-presence")]
                if self.store.tracking_answers() {
                    draft.repeats = draft.repeats.max(exchange.repeat(&self.store, &draft.text));
                }
            }
        }
        #[cfg(feature = "experimental-presence")]
        let requested = self.store.preferred_report(text);
        #[cfg(feature = "experimental-presence")]
        let guard = self
            .store
            .report_guard(text, lexical.as_ref().unwrap_or(&heard));
        let candidates = drafts.iter();
        #[cfg(feature = "experimental-presence")]
        let ownership = self.store.ownership_guard(text);
        #[cfg(feature = "experimental-presence")]
        let candidates = candidates.filter(|draft| {
            guard.permits(&draft.text) && (filled.is_some() || ownership.permits(&draft.text))
        });
        let said = candidates
            .max_by(|a, b| {
                #[cfg(feature = "experimental-presence")]
                if let Some(report) = requested {
                    let order = report
                        .supports_draft(&a.text)
                        .cmp(&report.supports_draft(&b.text));
                    if !order.is_eq() {
                        return order;
                    }
                }
                a.worth().total_cmp(&b.worth())
            })
            .cloned();
        #[cfg(feature = "experimental-presence")]
        let said = if let Some(first) = said
            .as_ref()
            .filter(|_| filled.is_none() && requested.is_none())
        {
            let repairs =
                self.store
                    .role_repairs(text, &first.text, drafts.iter().map(|d| d.text.as_str()));
            if repairs.is_empty() {
                said
            } else {
                let mask: Vec<_> = drafts
                    .iter()
                    .zip(repairs)
                    .map(|(draft, ok)| {
                        u8::from(ok && guard.permits(&draft.text) && ownership.permits(&draft.text))
                    })
                    .collect();
                eprintln!("role-mask {mask:?}");
                drafts
                    .iter()
                    .zip(mask)
                    .filter(|(_, ok)| *ok == 1)
                    .map(|(d, _)| d)
                    .max_by(|a, b| a.worth().total_cmp(&b.worth()))
                    .cloned()
                    .or(said)
            }
        } else {
            said
        };
        #[cfg(feature = "experimental-presence")]
        let said = if filled.is_none() && self.store.needs_attribute_source(text) {
            if self.store.is_local() && !drafts.is_empty() {
                eprintln!("attribute-gap");
            }
            None
        } else {
            said
        };
        #[cfg(feature = "experimental-presence")]
        if said.is_none() {
            filled = None;
        }
        let witnessed = last.as_ref().filter(|l| l.witnessed);
        #[cfg(feature = "experimental-deliberation")]
        if !frozen {
            let answer = said
                .as_ref()
                .map(|d| crate::experiences::Stack::read(&mut self.reader, &d.text, d.reading))
                .transpose()?;
            let episode = crate::experiences::Episode::new(intake, answer, rested, self.own);
            self.experiences.entry(who.to_owned()).or_default().observe(
                episode,
                landed.felt,
                self.disposition,
                witnessed.is_some_and(|w| w.told.is_some()),
            );
        }
        let answering = witnessed
            .and_then(|l| l.told.as_ref())
            .map(|(said, read)| (said.as_str(), *read));
        let earlier = witnessed.map(|l| l.text.as_str());
        observe("learn");
        #[cfg(feature = "experimental-presence")]
        let observation = lexical.as_ref().unwrap_or(&heard);
        #[cfg(not(feature = "experimental-presence"))]
        let observation = &heard;
        self.store
            .hear(who, earlier, answering, text, observation, speaker)?;
        let mut minded = self.store.talk_about(&subject);
        minded.truncate(IN_SUBJECT);
        lately.values_mut().for_each(|fresh| *fresh *= STALE);
        lately.retain(|_, fresh| *fresh > FORGOTTEN);
        if let Some(said) = &said {
            #[cfg(not(feature = "experimental-deliberation"))]
            subject.hear(&said.text);
            #[cfg(feature = "experimental-deliberation")]
            subject.hear_whole(&said.text);
            seen.hear(&said.text);
            #[cfg(feature = "experimental-presence")]
            if self.store.tracking_answers() {
                exchange.said(&self.store, &said.text);
            }
            lately.insert(said.text.clone(), 1.0);
        }
        self.last.insert(
            who.to_owned(),
            Last {
                history,
                subject,
                seen,
                lately,
                #[cfg(feature = "experimental-presence")]
                exchange,
                text: text.to_owned(),
                told: said.as_ref().map(|s| (s.text.clone(), s.reading)),
                witnessed: true,
            },
        );
        #[cfg(feature = "experimental-presence")]
        if !self.store.is_local() {
            self.save()?;
        }
        #[cfg(not(feature = "experimental-presence"))]
        self.save()?;

        Ok(Reply {
            said,
            filled,
            drafts,
            recalled,
            minded,
            wanted,
            heard,
            landed,
            speaker,
            own: self.own,
        })
    }

    /// Where a reply should leave someone: at the mind's own baseline, but
    /// never less glad, able or worthy than they already are.
    fn aim(&self, listener: Vadugwi) -> Vadugwi {
        let home = self.disposition.baseline;
        Vadugwi {
            v: home.v.max(listener.v),
            d: home.d.max(listener.d),
            w: home.w.max(listener.w),
            ..home
        }
    }

    fn draft(
        &mut self,
        listener: Vadugwi,
        heard: Vadugwi,
        fit: f64,
        text: String,
    ) -> io::Result<Composed> {
        let target = self.aim(listener);
        let aim = self.aim(heard).to_raw();
        let reading = self.reader.read(&text)?.felt;
        let predicted = receive(listener, reading, &self.listener_params);
        let apart = listener.distance_sq(target, &FEELING).sqrt();
        let progress = if apart > 0.0 {
            1.0 - predicted.distance_sq(target, &FEELING).sqrt() / apart
        } else {
            0.0
        };
        // From what was just said, not the smoothed state, and halfway rather
        // than by the learned shares, which swing widely in the first turns.
        let from = heard.to_raw();
        let to = reading.to_raw();
        let off = |x: Raw| -> f64 {
            let parts = (0..7).map(|k| FEELING[k] * (x[k] - aim[k]).powi(2));
            parts.sum::<f64>().sqrt()
        };
        let halfway = std::array::from_fn(|k| (from[k] + to[k]) / 2.0);
        let need = heard.distance_sq(Vadugwi::NEUTRAL, &FEELING).sqrt() / NEED;
        let steers = need.min(1.0) * (off(from) - off(halfway)) / 100.0;
        Ok(Composed {
            text,
            reading,
            predicted,
            progress,
            steers,
            fit,
            suits: self.store.suits(heard, reading),
            answers: 0.0,
            holds: 0.0,
            taught: 0.0,
            called: 0.0,
            worn: 0.0,
            recites: 0.0,
            attuned: 0.0,
            keeps: 0.0,
            agrees: 0.0,
            repeats: 0.0,
        })
    }

    /// A draft with everything the mind chooses by.
    fn weighed(
        &mut self,
        listener: Vadugwi,
        cue: &Cue<'_>,
        fit: f64,
        text: String,
    ) -> io::Result<Composed> {
        let [taught, called] = self.store.taught(cue, &text);
        Ok(Composed {
            answers: self.store.answering(cue, &text),
            holds: self.store.holds(cue, &text),
            taught,
            called,
            worn: self.store.worn(cue, &text),
            recites: self.store.recites(cue, &text),
            attuned: self.store.attuned(cue, &text),
            keeps: self.store.keeps(cue, &text),
            ..self.draft(listener, cue.felt, fit, text)?
        })
    }

    /// Start a new talk with `who`. What the last one was about, what was said
    /// in it and the mood it left are let go of. What the mind knows of them
    /// stays.
    pub fn begin(&mut self, who: &str) -> io::Result<()> {
        self.last.remove(who);
        if let Some(person) = self.people.get_mut(who) {
            person.state = Vadugwi::NEUTRAL;
            person.last_heard = Vadugwi::NEUTRAL;
            self.save()?;
        }
        Ok(())
    }

    /// Snapshot context before this participant's next turn.
    pub fn backdrop(&self, who: &str) -> crate::Backdrop {
        self.last
            .get(who)
            .map(|last| {
                last.history.before(
                    last.subject
                        .held()
                        .into_iter()
                        .map(|(w, x)| (w.to_owned(), x))
                        .collect(),
                )
            })
            .unwrap_or_default()
    }

    /// Whether a talk with `who` is under way.
    pub fn is_talking_with(&self, who: &str) -> bool {
        self.last.contains_key(who)
    }

    /// Take up a talk with `who` where it was left, from the lines of it they
    /// still have. Does nothing if the mind still has it in hand. How they
    /// felt is known from before, so the lines do not count for it twice.
    pub fn resume(&mut self, who: &str, lines: &[(Side, &str)]) -> io::Result<bool> {
        if lines.is_empty() || self.is_talking_with(who) {
            return Ok(false);
        }
        let known = self.people.get(who).copied();
        self.join(who, lines)?;
        if let Some(person) = known {
            self.people.insert(who.to_owned(), person);
        }
        Ok(true)
    }

    /// Come into a talk already under way: who said each line, the mind or
    /// `who`, and what. It takes in the subject and how they feel, and learns
    /// nothing.
    pub fn join(&mut self, who: &str, lines: &[(Side, &str)]) -> io::Result<()> {
        let mut last = Last {
            history: crate::history::History::default(),
            text: String::new(),
            told: None,
            subject: Subject::default(),
            seen: Subject::default(),
            lately: BTreeMap::new(),
            #[cfg(feature = "experimental-presence")]
            exchange: acts::Exchange::default(),
            witnessed: false,
        };
        for &(side, text) in lines {
            let felt = self.reader.read(text)?.felt;
            #[cfg(not(feature = "experimental-deliberation"))]
            last.subject.hear(text);
            #[cfg(feature = "experimental-deliberation")]
            last.subject.hear_whole(text);
            #[cfg(feature = "experimental-presence")]
            if self.store.tracking_answers() {
                match side {
                    Side::Mind => last.exchange.said(&self.store, text),
                    Side::Them => {
                        last.exchange.hear(&self.store, text);
                    }
                }
            }
            match side {
                Side::Mind => {
                    last.told = Some((text.to_owned(), felt));
                    last.lately.values_mut().for_each(|fresh| *fresh *= STALE);
                    last.lately.insert(text.to_owned(), 1.0);
                }
                Side::Them => {
                    last.history.push(felt);
                    let held = self.people.get(who);
                    let before = held.map_or(Vadugwi::NEUTRAL, |p| p.state);
                    let person = Person {
                        state: express(before, felt, &self.listener_params),
                        last_heard: felt,
                    };
                    self.people.insert(who.to_owned(), person);
                    last.text = text.to_owned();
                }
            }
        }
        self.last.insert(who.to_owned(), last);
        Ok(())
    }

    /// Learn from a tutor's marks on replies: which words and joins go over,
    /// and which do not. Returns how many lessons had something to teach,
    /// which takes a good reply and a bad one.
    pub fn tutor(&mut self, lessons: &[Lesson], rounds: usize) -> io::Result<usize> {
        let mut ready = Vec::new();
        let (mut subjects, mut felts) = (Vec::new(), Vec::new());
        for lesson in lessons {
            if std::iter::once(&lesson.remark)
                .chain(lesson.drafts.iter().map(|d| &d.text))
                .any(|s| clanker_memory::boundary(s) != clanker_memory::Boundary::Closed)
            {
                continue;
            }
            let good = lesson.drafts.iter().filter(|d| d.good).count();
            let best = lesson.drafts.iter().filter(|d| d.best).count();
            if good == 0 || (good == lesson.drafts.len() && (best == 0 || best == good)) {
                continue;
            }
            let felt = self.reader.read(&lesson.remark)?.felt;
            let mut subject = Subject::default();
            subject.hear(&lesson.remark);
            subjects.push(subject);
            felts.push((lesson, felt));
        }
        for ((lesson, felt), subject) in felts.into_iter().zip(&subjects) {
            let cue = Cue {
                text: &lesson.remark,
                subject,
                felt,
                earlier: None,
                state: felt,
                target: self.aim(felt),
            };
            let mut worth = Vec::new();
            for draft in &lesson.drafts {
                let weighed = self.weighed(felt, &cue, 0.0, draft.text.clone())?;
                worth.push(weighed.worth() - TAUGHT * weighed.taught - CALLED * weighed.called);
            }
            ready.push((cue, &lesson.drafts, worth));
        }
        // Long replies are marked down more often. That is learned apart and
        // then left out, so that no word is blamed for the company it kept.
        let mut long = -SAYS;
        for round in 0..rounds {
            let rate = LESSON / (1 + round) as f64;
            for (cue, drafts, worth) in &ready {
                let lengths = drafts.iter().map(|d| says(&d.text));
                let worth: Vec<f64> = lengths
                    .clone()
                    .zip(worth)
                    .map(|(l, w)| w + long * l)
                    .collect();
                let moves = self.store.lesson(cue, drafts, &worth, rate);
                long += LENGTH * rate * lengths.zip(moves).map(|(l, m)| l * m).sum::<f64>();
            }
        }
        self.store.settle()?;
        Ok(ready.len())
    }

    /// Read a book, and keep what it does to the weights. Returns how many
    /// sentences went by. Reading moves the mind's own mood as a listener.
    pub fn read_book(&mut self, text: &str) -> io::Result<usize> {
        let sentences = clanker_memory::passages(text);
        for sentence in &sentences {
            let reading = self.reader.read(sentence)?;
            self.own = receive(self.rested(), reading.felt, &self.own_params);
            self.store.read(sentence, &reading);
        }
        self.store.settle()?;
        self.save()?;
        Ok(sentences.len())
    }

    /// Listen to someone else's conversation, turn by turn with how each
    /// read, and learn which words answer which. Call [`Mind::rest`] after
    /// the last one.
    pub fn overhear(&mut self, turns: &[(&str, &Reading)]) {
        if turns.len() < 2
            || turns
                .iter()
                .any(|(s, _)| clanker_memory::boundary(s) != clanker_memory::Boundary::Closed)
        {
            return;
        }
        if let Some((text, reading)) = turns.first() {
            self.store.read(text, reading);
        }
        self.overhear_talk(turns.iter().map(|t| t.0));
        for (n, pair) in turns.windows(2).enumerate() {
            let ((before, felt), (text, reading)) = (pair[0], pair[1]);
            let earlier = n.checked_sub(1).map(|n| turns[n].0);
            self.store
                .overhear(earlier, (before, felt.felt), text, reading);
        }
    }

    /// Learn from the lines of one conversation which words share a talk.
    pub fn overhear_talk<'a>(&mut self, lines: impl Iterator<Item = &'a str>) {
        let mut subject = Subject::default();
        lines.for_each(|line| self.store.overhear_talk(&mut subject, line));
    }

    /// Listen to a file of conversations: one turn per line, a blank line
    /// between them. Returns how many turns went by.
    pub fn overhear_all(
        &mut self,
        repo_root: &Path,
        talk: &str,
        engines: usize,
    ) -> io::Result<usize> {
        let groups = crate::training::conversations(talk);
        let turns: Vec<&str> = groups.iter().flatten().copied().collect();
        if turns.is_empty() {
            return Ok(0);
        }
        let readings = read_all(repo_root, &turns, engines)?;
        let mut at = turns.iter().copied().zip(&readings);
        for group in groups {
            let part: Vec<_> = at.by_ref().take(group.len()).collect();
            self.overhear(&part);
        }
        self.store.fade();
        // Words can only be sorted once it is known how they are used, and
        // which kinds follow which only once they are sorted.
        self.store.sort();
        turns.iter().for_each(|turn| self.store.shape(turn));
        self.rest()?;
        Ok(turns.len())
    }

    /// Let what was met only once fade, and settle the rest.
    pub fn rest(&mut self) -> io::Result<()> {
        self.store.fade();
        self.store.settle()
    }

    /// Flush everything.
    pub fn close(mut self) -> io::Result<()> {
        self.store.flush_each_write(true);
        self.store.settle()?;
        self.durable = true;
        self.save()
    }

    fn rested(&self) -> Vadugwi {
        let (own, home) = (self.own.to_raw(), self.disposition.baseline.to_raw());
        Vadugwi::from_raw(&std::array::from_fn(|k| own[k] + REST * (home[k] - own[k])))
    }

    fn relearn(&mut self) {
        self.listener_params.contagion = self
            .estimator
            .estimate(&Params::default().contagion, PRIOR_WEIGHT);
    }

    fn save(&self) -> io::Result<()> {
        let saved = Saved {
            own: self.own,
            estimator: self.estimator.clone(),
            people: self.people.clone(),
        };
        saved::save(&self.state_path, &saved, self.durable)
    }
}

#[cfg(test)]
mod contributions_tests {
    use super::*;

    struct PlainReader;

    impl Reader for PlainReader {
        fn read(&mut self, _text: &str) -> io::Result<Reading> {
            Ok(Reading::from(Vadugwi::NEUTRAL))
        }
    }

    fn draft(text: &str, scale: f64) -> Composed {
        let feeling = Vadugwi::from_raw(&[scale, -scale, scale * 0.5, 0.0, 0.25, -0.25, 0.0]);
        Composed {
            text: text.to_owned(),
            reading: feeling,
            predicted: feeling,
            progress: scale,
            steers: scale * 0.11,
            fit: scale * -0.17,
            suits: 0.0,
            answers: scale * 0.13,
            holds: scale * -0.19,
            taught: scale * 0.23,
            called: scale * -0.29,
            worn: scale * 0.31,
            recites: scale * -0.37,
            attuned: scale * 0.41,
            keeps: scale * -0.43,
            agrees: scale * 0.47,
            repeats: scale * -0.53,
        }
    }

    fn previous_worth(c: &Composed) -> f64 {
        ANSWERS * c.answers
            + HOLDS * c.holds
            + STEER * c.steers
            + FIT * c.fit
            + TAUGHT * c.taught
            + CALLED * c.called
            + WORN * c.worn
            + RECITES * c.recites
            + ATTUNED * c.attuned
            + KEEPS * c.keeps
            + AGREES * c.agrees
            + REPEATS * c.repeats
            + SAYS * says(&c.text)
            + MORE * (sentences(&c.text) - 1.0)
    }

    #[test]
    fn contributions_preserve_the_previous_exact_sum() {
        for c in [
            draft("A short answer.", 0.0),
            draft("Several words, across two thoughts. Another follows?", 1.0),
            draft(
                "A rather longer answer with varied signed measurements!",
                -3.75,
            ),
        ] {
            assert_eq!(c.worth().to_bits(), previous_worth(&c).to_bits());
            assert_eq!(c.contributions().len(), 14);
            assert_eq!(
                c.contributions().map(|(name, _)| name),
                [
                    "answers", "holds", "steers", "fit", "taught", "called", "worn", "recites",
                    "attuned", "keeps", "agrees", "repeats", "length", "more"
                ]
            );
        }
    }

    #[test]
    fn hear_observed_reports_only_the_phases_it_reaches_in_order() {
        let path = std::env::temp_dir().join(format!(
            "clanker-mind-observer-{}-{}.words",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut mind = Mind::open(&path, PlainReader, Disposition::HALF_FULL, false).unwrap();
        let mut phases = Vec::new();
        mind.hear_observed("observer-test", "hello.", |phase| phases.push(phase))
            .unwrap();
        assert_eq!(
            phases,
            ["read", "state", "topic", "recall", "facts", "draft", "score", "learn"]
        );
        drop(mind);
        for ext in ["words", "fresh", "mind"] {
            let _ = std::fs::remove_file(path.with_extension(ext));
        }
    }
}
