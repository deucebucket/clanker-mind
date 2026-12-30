#[cfg(feature = "experimental-presence")]
mod presence;
#[cfg(feature = "experimental-presence")]
pub use presence::{
    AffectFrame, AttributeSchool, Attributes, Disagreement, DreamBank, Inquiry, Local, OwnershipGuard,
    PastForms, PredicateSchool, ReportGuard, RoleReceipt, StateReport, Suspension,
};
mod projection;
pub use projection::{WebEdge, WebView};
mod idle;
pub use idle::{IdleCycle, IdleOutput, Origin};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clanker_dynamics::{receive, Params};
use clanker_vadugwi::{Class, Phase, Raw, Reading, Vadugwi};

use crate::claims::{ask, claims, Ask, Names, Owner, NAME};
use crate::classes::Classes;
use crate::codec::{Pack, Unpack};
use crate::company::{Company, Subject};
use crate::deeds::Deeds;
use crate::manner::Manner;
use crate::tagger::{tag, Kinds, Parsed, Part};
use crate::voice::{Fluency, Marked, Moment, Voice};
use crate::web::{tokenize, Web, WordId};

/// What a weights file starts with, before the digit of its version.
const MAGIC: &[u8; 7] = b"CLKWTS0";
/// The version written. Every one from [`OLDEST`] on can be read.
const VERSION: u8 = 9;
const OLDEST: u8 = 4;
/// Intent is not a feeling a word carries.
const FEELING: Raw = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0];
/// Feeling distance at which a tie's fit to a mood has fallen to 1/e.
const FIT_SCALE: f64 = 64.0;
/// Ties looked at before choosing the ones whose feeling fits.
const LINK_POOL: usize = 48;
/// How much more a tie the listener made themselves counts than one learned
/// from everyone.
const THEIR_OWN: f64 = 2.0;
/// Meetings below which a weight fades after a long read.
const FADE: u32 = 2;
/// Talks two words must have shared to stay tied after a long read.
const TALKS: u32 = 3;

/// Why a store could not be opened.
#[derive(Debug)]
pub enum OpenError {
    /// The file system refused.
    Io(io::Error),
    /// The file is not a weights file, or is damaged.
    Damaged(PathBuf),
}

impl From<io::Error> for OpenError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// Everything held about one word.
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    /// The word.
    pub word: String,
    /// How often it has been met.
    pub weight: u32,
    /// How things have read, on average, when it was there.
    pub feeling: Vadugwi,
    /// The engine's class for it, every one it has been, most often first.
    pub classes: Vec<(Class, u32)>,
    /// How firmly it holds its feeling. `None` until the engine has met it.
    pub phase: Option<Phase>,
    /// The jobs it could do in a sentence, with how often it was surely
    /// seen doing each.
    pub could_be: Vec<(Part, u32)>,
}

/// A tie from one word to another. The tie has a feeling of its own: how
/// things read when the two words were together, which can differ from how
/// either word reads in other company.
#[derive(Clone, PartialEq, Debug)]
pub struct Link {
    /// The word at the other end.
    pub word: String,
    /// How much more often the two meet than chance would have it.
    pub strength: f64,
    /// How things read, on average, when the two were together.
    pub feeling: Vadugwi,
    /// How often the two have met.
    pub shared: u32,
}

/// A word that came to mind.
#[derive(Clone, PartialEq, Debug)]
pub struct Recalled {
    /// The word.
    pub word: String,
    /// The word in the remark that brought it up.
    pub via: String,
    /// How strongly it came: the tie, times the weight of the part `via`
    /// plays in the remark, times how well it would help.
    pub strength: f64,
    /// How things read when the two were together.
    pub feeling: Vadugwi,
    /// Whether the listener tied these two themselves.
    pub theirs: bool,
}

/// Bounded indirect associations inspected during one idle reflection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reflection {
    /// Two-link candidate paths inspected.
    pub checked: usize,
    /// Indirect targets supported by at least two distinct middle words.
    pub inferred: usize,
    /// Strongest supported indirect target, or zero when none was found.
    pub strength: f64,
    /// A strongest supported two-link association, or a positive fallback
    /// path when no target has multiple independent supports.
    pub path: Vec<String>,
    /// Words recalled by the settled voice along `path`, when available.
    pub fragment: Vec<String>,
}

/// What prompts a recall.
#[derive(Clone, Copy, Debug)]
pub struct Cue<'a> {
    /// What the listener just said.
    pub text: &'a str,
    /// How it read.
    pub felt: Vadugwi,
    /// The line they said it in answer to, if there was one.
    pub earlier: Option<&'a str>,
    /// What the talk is about, this line included.
    pub subject: &'a Subject,
    /// How the listener feels now.
    pub state: Vadugwi,
    /// Where they should end up; their baseline.
    pub target: Vadugwi,
}

/// A question answered by filling the place it left open.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Filled {
    /// The answer as a sentence.
    pub text: String,
    /// The thing asked for.
    pub thing: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Fact {
    verb: String,
    value: String,
    /// Known from the start, not from being told.
    lived: bool,
}

/// One person: the words they use, how those felt, and what is theirs.
#[derive(Default)]
struct Person {
    web: Web,
    facts: BTreeMap<String, Fact>,
    deeds: Deeds,
}

#[derive(Default)]
struct Weights {
    web: Web,
    voice: Voice,
    company: Company,
    kinds: Kinds,
    classes: Classes,
    manner: Manner,
    names: Names,
    people: BTreeMap<String, Person>,
    /// What the mind knows of itself.
    own: BTreeMap<String, Fact>,
}

/// How a fact is stored: a later telling replaces an earlier one, and
/// nothing told replaces what was known from the start.
fn state(facts: &mut BTreeMap<String, Fact>, thing: String, fact: Fact) {
    if fact.lived || facts.get(&thing).is_none_or(|held| !held.lived) {
        facts.insert(thing, fact);
    }
}

/// Render a compact nested-attribute key as ordinary possessive wording.
fn shown_thing(thing: &str) -> String {
    let Some(nested) = thing.strip_prefix('@') else {
        return thing.to_owned();
    };
    let Some((relation, attribute)) = nested.split_once('/') else {
        return thing.to_owned();
    };
    if let Some(relation) = relation.strip_suffix('\'') {
        format!("{relation}' {attribute}")
    } else {
        format!("{relation}'s {attribute}")
    }
}

fn pack_facts(out: &mut Pack, facts: &BTreeMap<String, Fact>) {
    out.u32(facts.len() as u32);
    for (thing, fact) in facts {
        out.text(thing);
        out.text(&fact.verb);
        out.text(&fact.value);
        out.u32(u32::from(fact.lived));
    }
}

fn unpack_facts(from: &mut Unpack<'_>) -> Option<BTreeMap<String, Fact>> {
    let mut facts = BTreeMap::new();
    for _ in 0..from.u32()? {
        let thing = from.text()?;
        let fact = Fact {
            verb: from.text()?,
            value: from.text()?,
            lived: from.u32()? != 0,
        };
        facts.insert(thing, fact);
    }
    Some(facts)
}

/// The sentences of a remark, each keeping its closing mark.
fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive(['.', '!', '?', ';'])
}

impl Weights {
    fn words(&mut self, text: &str, reading: &Reading, syntax: bool) {
        self.classes.learn(&reading.words);
        if syntax {
            for sentence in sentences(text) {
                let parsed = tag(sentence, &self.kinds);
                #[cfg(feature = "experimental-presence")]
                self.voice.invalidate_slots();
                self.kinds.learn(&parsed);
            }
        }
        self.web.learn(text, reading.felt);
        for claim in claims(text, &self.names) {
            if claim.thing == NAME && !claim.value.contains(' ') {
                *self.names.entry(claim.value.to_lowercase()).or_default() += 1;
            }
        }
    }

    fn told(&mut self, who: &str, before: Option<&str>, text: &str, after: Vadugwi) {
        let person = self.people.entry(who.to_owned()).or_default();
        person.web.learn(text, after);
        for sentence in sentences(text) {
            person.deeds.learn(&tag(sentence, &self.kinds));
        }
        if let Some(before) = before {
            person.web.follow(before, text, after);
        }
        for claim in claims(text, &self.names) {
            let fact = Fact {
                verb: claim.verb,
                value: claim.value,
                lived: false,
            };
            match claim.owner {
                Owner::Speaker => state(&mut person.facts, claim.thing, fact),
                Owner::Listener => state(&mut self.own, claim.thing, fact),
            }
        }
    }

    fn absorb(&mut self, other: Weights) {
        self.web.absorb(&other.web);
        self.voice.absorb(&other.voice);
        self.company.absorb(&other.company);
        self.kinds.absorb(&other.kinds);
        self.classes.absorb(&other.classes);
        self.manner.absorb(&other.manner);
        for (name, n) in other.names {
            *self.names.entry(name).or_default() += n;
        }
        for (who, theirs) in other.people {
            let held = self.people.entry(who).or_default();
            held.web.absorb(&theirs.web);
            held.deeds.absorb(theirs.deeds);
            for (thing, fact) in theirs.facts {
                state(&mut held.facts, thing, fact);
            }
        }
        for (thing, fact) in other.own {
            state(&mut self.own, thing, fact);
        }
    }

    /// Every list of words is kept by the alphabet, never as they came.
    fn put_in_order(&mut self) {
        self.web.put_in_order();
        self.voice.put_in_order();
        self.company.put_in_order();
        for person in self.people.values_mut() {
            person.web.put_in_order();
        }
    }

    fn pack(&self, out: &mut Pack) {
        self.web.pack(out);
        self.voice.pack(out);
        self.kinds.pack(out);
        self.classes.pack(out);
        self.manner.pack(out);
        let names: BTreeMap<_, _> = self.names.iter().collect();
        out.u32(names.len() as u32);
        for (name, &n) in names {
            out.text(name);
            out.u32(n);
        }
        out.u32(self.people.len() as u32);
        for (who, person) in &self.people {
            out.text(who);
            person.web.pack(out);
            pack_facts(out, &person.facts);
            person.deeds.pack(out);
        }
        pack_facts(out, &self.own);
        self.company.pack(out);
    }

    fn unpack(from: &mut Unpack<'_>, version: u8) -> Option<Self> {
        let web = Web::unpack(from)?;
        let voice = Voice::unpack(from, version)?;
        let kinds = Kinds::unpack(from)?;
        let classes = Classes::unpack(from)?;
        let manner = Manner::unpack(from)?;
        let mut names = Names::new();
        for _ in 0..from.u32()? {
            names.insert(from.text()?, from.u32()?);
        }
        let mut people = BTreeMap::new();
        for _ in 0..from.u32()? {
            let who = from.text()?;
            let web = Web::unpack(from)?;
            let facts = unpack_facts(from)?;
            let deeds = Deeds::unpack(from)?;
            people.insert(who, Person { web, facts, deeds });
        }
        let own = unpack_facts(from)?;
        // Files before version 9 say nothing of talks as a whole.
        let company = if version >= 9 {
            Company::unpack(from)?
        } else {
            Company::default()
        };
        Some(Self {
            web,
            voice,
            company,
            kinds,
            classes,
            manner,
            names,
            people,
            own,
        })
    }
}

/// Words, their weights, their feelings, their classes and the ties between
/// them. No sentence is kept: a text changes the weights and is gone.
///
/// Two files hold it. The settled one has everything up to the last time
/// the weights were settled. The fresh one, beside it, has what was learned
/// since; it is small, so it can be rewritten after every remark.
pub struct MemoryStore {
    path: PathBuf,
    all: Weights,
    fresh: Weights,
    /// Which settling the fresh weights came after. A fresh file from
    /// before the last settling is already counted and is ignored.
    settled: u32,
    durable: bool,
    accept_chat_examples: bool,
    #[cfg(feature = "experimental-presence")]
    local: Option<Box<Local>>,
}

impl MemoryStore {
    /// Inspect a small rotating slice of learned word associations without
    /// changing stored memory. Inferences are returned for this tick only.
    pub fn reflect(&self, tick: u64) -> Reflection {
        let (checked, inferred, strength, path) =
            self.all.company.reflect(&self.fresh.company, tick);
        let fragment = self.all.voice.reflect(&path, tick, &self.fresh.voice);
        Reflection {
            checked,
            inferred,
            strength,
            path,
            fragment,
        }
    }

    /// Open the weights at `path`, or start with none if absent.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, OpenError> {
        let path = path.as_ref().to_owned();
        let (settled, mut all) = load(&path)?.unwrap_or_default();
        let mut fresh = Weights::default();
        if let Some((after, newer)) = load(&fresh_path(&path))? {
            if after == settled {
                let (_, again) = load(&fresh_path(&path))?.expect("just read");
                all.absorb(newer);
                fresh = again;
            }
        }
        Ok(Self {
            path,
            all,
            fresh,
            settled,
            durable: true,
            accept_chat_examples: true,
            #[cfg(feature = "experimental-presence")]
            local: None,
        })
    }

    /// Whether each save waits for the device (the default).
    pub fn flush_each_write(&mut self, on: bool) {
        self.durable = on;
    }

    /// Exclude unreviewed chat from voice, sentence shape and syntax training.
    /// Person, topic, word weights and emotional feedback still work.
    pub fn exclude_chat_examples(&mut self) {
        self.accept_chat_examples = false;
    }

    /// Learn from a sentence read somewhere. Call [`MemoryStore::settle`]
    /// when the reading is done.
    pub fn read(&mut self, text: &str, reading: &Reading) {
        let syntax = crate::boundary(text) == crate::Boundary::Closed;
        self.all.words(text, reading, syntax);
        if syntax {
            self.all.voice.read(text);
        }
    }

    /// Learn from a reply overheard: `text` answered `before`, which came
    /// after `earlier`. Call [`MemoryStore::settle`] when the reading is done.
    pub fn overhear(
        &mut self,
        earlier: Option<&str>,
        before: (&str, Vadugwi),
        text: &str,
        reading: &Reading,
    ) {
        if [Some(text), Some(before.0), earlier]
            .into_iter()
            .flatten()
            .any(|s| crate::boundary(s) != crate::Boundary::Closed)
        {
            return;
        }
        self.all.words(text, reading, true);
        let names = &self.all.names;
        self.all
            .voice
            .reply(earlier, before.0, before.1, text, reading.felt, names);
        self.all.manner.learn(before.1, reading.felt);
    }

    /// Learn from what `who` just said, which read as `reading` and left them
    /// feeling `after`. `earlier` is what they said before it and
    /// `answering` what the mind had said to them, if anything.
    pub fn hear(
        &mut self,
        who: &str,
        earlier: Option<&str>,
        answering: Option<(&str, Vadugwi)>,
        text: &str,
        reading: &Reading,
        after: Vadugwi,
    ) -> io::Result<()> {
        #[cfg(feature = "experimental-presence")]
        if let Some(active) = &mut self.local {
            active.reports.observe(text, reading, &self.all);
            active.reports.advance_inquiry(text);
            active.learn(text, after, &self.all);
            return Ok(());
        }
        // Both count by the settled kinds: what is fresh is too little to
        // sort words by.
        let syntax = self.accept_chat_examples && crate::boundary(text) == crate::Boundary::Closed;
        let shapes = if syntax {
            self.all.voice.shapes(text)
        } else {
            Vec::new()
        };
        for weights in [&mut self.all, &mut self.fresh] {
            weights.words(text, reading, syntax);
            if syntax {
                shapes.iter().for_each(|s| weights.voice.shape.learn(s));
                weights.voice.read(text);
                if let Some((said, read)) = answering {
                    weights
                        .voice
                        .reply(earlier, said, read, text, reading.felt, &weights.names);
                }
            }
            if let Some((_, read)) = answering {
                weights.manner.learn(read, reading.felt);
            }
            weights.told(who, earlier, text, after);
        }
        self.save_fresh()
    }

    /// Learn which words share a talk from a line someone else said in one
    /// about `subject`, which then takes it in.
    pub fn overhear_talk(&mut self, subject: &mut Subject, text: &str) {
        self.all.company.learn(subject, text);
        subject.hear(text);
    }

    /// The same from a line said to the mind. It is saved with the rest.
    pub fn follow_talk(&mut self, subject: &mut Subject, text: &str) {
        #[cfg(feature = "experimental-presence")]
        if let Some(active) = &mut self.local {
            active.prepare(text, &self.all);
            subject.hear(text);
            return;
        }
        self.all.company.learn(subject, text);
        self.fresh.company.learn(subject, text);
        subject.hear(text);
    }

    /// Know something about itself from the start.
    pub fn know_self(&mut self, thing: &str, value: &str) -> io::Result<()> {
        for weights in [&mut self.all, &mut self.fresh] {
            let fact = Fact {
                verb: "is".to_owned(),
                value: value.to_owned(),
                lived: true,
            };
            state(&mut weights.own, thing.to_owned(), fact);
        }
        self.save_fresh()
    }

    /// Know what someone goes by, unless they have said otherwise.
    pub fn introduce(&mut self, who: &str, name: &str) {
        for weights in [&mut self.all, &mut self.fresh] {
            let person = weights.people.entry(who.to_owned()).or_default();
            person.facts.entry(NAME.to_owned()).or_insert_with(|| Fact {
                verb: "is".to_owned(),
                value: name.to_owned(),
                lived: false,
            });
        }
    }

    /// Sort words into kinds by how they have been used, if that has not been
    /// done.
    pub fn sort(&mut self) {
        if !self.all.voice.shape.is_sorted() {
            self.all.voice.sort();
        }
    }

    /// Learn which kinds of words follow which from a text whose words are
    /// already learned. Call [`MemoryStore::settle`] when done.
    pub fn shape(&mut self, text: &str) {
        if crate::boundary(text) != crate::Boundary::Closed {
            return;
        }
        for sentence in self.all.voice.shapes(text) {
            self.all.voice.shape.learn(&sentence);
        }
    }

    /// Let what was met only once fade.
    pub fn fade(&mut self) {
        self.all.web.fade(FADE);
        self.all.voice.fade(FADE);
        self.all.company.fade(TALKS);
    }

    /// Write every weight as settled.
    pub fn settle(&mut self) -> io::Result<()> {
        self.all.put_in_order();
        save(&self.path, self.settled + 1, &self.all, self.durable)?;
        self.settled += 1;
        self.fresh = Weights::default();
        self.save_fresh()
    }

    fn save_fresh(&mut self) -> io::Result<()> {
        self.fresh.put_in_order();
        save(
            &fresh_path(&self.path),
            self.settled,
            &self.fresh,
            self.durable,
        )
    }

    /// Distinct content words held.
    pub fn len(&self) -> usize {
        self.all.web.words().count()
    }

    /// Whether nothing has been learned.
    pub fn is_empty(&self) -> bool {
        self.all.web.met() == 0
    }

    /// Weights held between words: ties of company, word orders, and
    /// answering ties.
    pub fn ties(&self) -> (usize, usize, usize) {
        let (orders, answers) = self.all.voice.size();
        (self.all.web.ties(), orders, answers)
    }

    /// Everything held about a word.
    pub fn entry(&self, word: &str) -> Option<Entry> {
        let word = word.to_lowercase();
        let classes = self.all.classes.of(&word);
        // Words like "not" are classed but keep company with everything, so
        // the web leaves them out.
        let (weight, feeling) = match self.all.web.id(&word) {
            Some(id) => {
                let held = self.all.web.weight(id);
                (held.count, held.feeling())
            }
            None if classes.is_empty() => return None,
            None => (classes.iter().map(|c| c.1).sum(), Vadugwi::NEUTRAL),
        };
        Some(Entry {
            weight,
            feeling,
            classes,
            phase: self.all.classes.phase(&word),
            could_be: self.could_be(&word),
            word,
        })
    }

    /// What a word could be, from the clear spots it has been met in.
    pub fn could_be(&self, word: &str) -> Vec<(Part, u32)> {
        self.all.kinds.could_be(&word.to_lowercase())
    }

    /// Sort a sentence into its parts, using everything counted so far.
    pub fn parse(&self, text: &str) -> Parsed {
        tag(text, &self.all.kinds)
    }

    /// Whether a word has been met often enough to count as understood.
    pub fn understands(&self, word: &str) -> bool {
        let web = &self.all.web;
        web.id(word).is_some_and(|id| web.understood(id))
    }

    /// How many words have tipped into something understood.
    pub fn understood(&self) -> usize {
        let least = crate::web::TIP_WEIGHT;
        let words = self.all.web.words();
        words.filter(|(_, w)| w.count >= least).count()
    }

    /// What a word brings to mind, best first. With a `mood`, a tie counts
    /// for more the closer its own feeling is to that mood: the same word
    /// leads to different places when said in different spirits.
    pub fn links(&self, word: &str, mood: Option<Vadugwi>, limit: usize) -> Vec<Link> {
        links(&self.all.web, word, mood, limit)
    }

    /// The words a remark brings to mind for `who`, strongest first.
    ///
    /// Each part of the remark is its own branch: the thing it is about
    /// leads further than the words around it. A word is favoured for being
    /// tied to the cue, for being tied by the listener themselves, and for
    /// a feeling that is predicted to move them toward `cue.target`.
    pub fn recall(&self, who: &str, cue: &Cue<'_>, limit: usize, params: &Params) -> Vec<Recalled> {
        self.recall_threshold(who, cue, limit, params, crate::web::TIP_WEIGHT)
    }

    /// Frozen trial only. Compare the same readings at several thresholds.
    #[cfg(feature = "experimental-presence")]
    pub fn trial_recall(&self, cue: &Cue<'_>, least: u32) -> Vec<Recalled> {
        self.recall_threshold("", cue, 8, &Params::default(), least)
    }

    fn recall_threshold(
        &self,
        who: &str,
        cue: &Cue<'_>,
        limit: usize,
        params: &Params,
        least: u32,
    ) -> Vec<Recalled> {
        let parts = self.parse(cue.text);
        let said: Vec<String> = tokenize(cue.text).collect();
        let present: std::collections::BTreeSet<_> = said.iter().collect();
        let mut visited = std::collections::BTreeSet::new();
        let pool = if limit == usize::MAX {
            limit
        } else {
            LINK_POOL
        };
        let gap = cue.state.distance_sq(cue.target, &FEELING).sqrt();
        let theirs = self.all.people.get(who).map(|p| &p.web);
        let mut best: BTreeMap<String, Recalled> = BTreeMap::new();
        for via in &said {
            if !visited.insert(via) {
                continue;
            }
            let part = parts.words.iter().find(|t| t.word == *via).map(|t| t.part);
            let branch = match part {
                Some(Part::Thing) => 1.0,
                Some(Part::Describer) => 0.8,
                Some(Part::Action) => 0.6,
                _ => 0.2,
            };
            #[cfg(feature = "experimental-presence")]
            if let Some(active) = &self.local {
                for (word, weight, feeling, own) in active.associations(via) {
                    if present.contains(word) {
                        continue;
                    }
                    let left = receive(cue.state, feeling, params)
                        .distance_sq(cue.target, &FEELING)
                        .sqrt();
                    let progress = ((gap - left) / gap.max(1.)).clamp(-1., 1.);
                    // Reserve half the signal for observed co-occurrence. When
                    // already at the target, mood fit alone can go to zero.
                    let strength = weight * branch * (0.5 + 0.25 * progress);
                    if strength > 0. && best.get(word).is_none_or(|r| r.strength < strength) {
                        best.insert(
                            word.clone(),
                            Recalled {
                                word: word.clone(),
                                via: via.clone(),
                                strength,
                                feeling,
                                theirs: own,
                            },
                        );
                    }
                }
            }
            for (web, own) in [(theirs, true), (Some(&self.all.web), false)] {
                let Some(web) = web else { continue };
                if !own && !web.id(via).is_some_and(|id| web.weight(id).count >= least) {
                    continue;
                }
                for link in links(web, via, None, pool) {
                    if present.contains(&link.word) {
                        continue;
                    }
                    let landed = receive(cue.state, link.feeling, params);
                    let left = landed.distance_sq(cue.target, &FEELING).sqrt();
                    let progress = ((gap - left) / gap.max(1.0)).clamp(-1.0, 1.0);
                    let strength = link.strength
                        * branch
                        * if own { THEIR_OWN } else { 1.0 }
                        * (1.0 + progress)
                        / 2.0;
                    if best.get(&link.word).is_none_or(|b| b.strength < strength) {
                        let word = Recalled {
                            word: link.word.clone(),
                            via: via.clone(),
                            strength,
                            feeling: link.feeling,
                            theirs: own,
                        };
                        best.insert(link.word, word);
                    }
                }
            }
        }
        let mut out: Vec<Recalled> = best.into_values().collect();
        out.sort_by(|a, b| b.strength.total_cmp(&a.strength).then(a.word.cmp(&b.word)));
        out.truncate(limit);
        out
    }

    /// What a remark asks for about the two people talking.
    pub fn asks(&self, text: &str) -> Option<Ask> {
        ask(text)
    }

    // Lookup, voice substitution and conflict checks must agree on whose
    // testimony can establish a self fact in the frozen experiment.
    fn self_record(&self, thing: &str) -> Option<&Fact> {
        let record = self.all.own.get(thing)?;
        #[cfg(feature = "experimental-presence")]
        if !record.lived && self.needs_self_source() {
            return None;
        }
        Some(record)
    }

    /// Answer a question from `who` by filling the place it leaves open.
    /// `None` when it asks for nothing the mind keeps, or for something it
    /// does not know.
    pub fn fill(&self, who: &str, text: &str) -> Option<Filled> {
        #[cfg(feature = "experimental-presence")]
        if let Some((thing, value)) = self.attribute_request(text) {
            return value.map(|text| Filled { text, thing });
        }
        let person = self.all.people.get(who);
        let announced = |value: &str| match self.all.voice.marker(value) {
            Some(marker) => format!("{marker} {value}"),
            None => value.to_owned(),
        };
        for sentence in sentences(text) {
            let asked = self.parse(sentence);
            let action = person.and_then(|p| p.deeds.fill(&asked));
            #[cfg(feature = "experimental-presence")]
            let action = self
                .local
                .as_ref()
                .and_then(|l| l.fill_deed(&asked))
                .or(action);
            if let Some((action, thing)) = action {
                return Some(Filled {
                    text: format!("You {action} {}.", announced(thing)),
                    thing: thing.to_owned(),
                });
            }
        }
        let theirs = person.map(|p| &p.facts);
        let (owner, thing, whole) = match ask(text)? {
            Ask::Value(owner, thing) => (owner, thing, false),
            Ask::Who(owner) => (owner, NAME.to_owned(), true),
            Ask::State(_) => return None,
        };
        let fact = match owner {
            Owner::Speaker => {
                let value = theirs.and_then(|f| f.get(&thing));
                #[cfg(feature = "experimental-presence")]
                let value = self.local.as_ref().and_then(|l| l.fact(&thing)).or(value);
                value
            }
            Owner::Listener => self.self_record(&thing),
        }?;
        let (verb, value, shown) = (&fact.verb, announced(&fact.value), shown_thing(&thing));
        let text = match (owner, whole) {
            (Owner::Speaker, true) => format!("You are {value}."),
            (Owner::Listener, true) => format!("I am {value}."),
            (Owner::Speaker, false) => format!("Your {shown} {verb} {value}."),
            (Owner::Listener, false) => format!("My {shown} {verb} {value}."),
        };
        Some(Filled { text, thing })
    }

    /// What someone has said a thing of theirs is.
    pub fn fact(&self, who: &str, thing: &str) -> Option<&str> {
        let facts = &self.all.people.get(who)?.facts;
        facts.get(thing).map(|f| f.value.as_str())
    }

    fn pull(&self, cue: &Cue<'_>, recalled: &[Recalled]) -> HashMap<String, f64> {
        // A weak transfer must stay weak when it is the only recalled word.
        #[cfg(feature = "experimental-presence")]
        if self.is_local() {
            let mut pull = in_mind(cue, recalled, 1.);
            if let Some((a, b)) = self.local.as_ref().and_then(|l| l.prior_options(cue.text)) {
                for alternative in [a, b] {
                    if tokenize(&alternative).any(|word| word == alternative) {
                        pull.insert(alternative, 1.);
                    }
                }
            }
            if let Some(report) = self.requested_state(cue.text) {
                // A word-level cue is unsigned. Never turn a denial into a
                // positive assertion by boosting the predicate on its own.
                if !report.negated {
                    pull.insert(report.predicate.clone(), 1.);
                }
            }
            if let Some((_, evidence)) = self
                .local
                .as_ref()
                .and_then(|l| l.meanings.as_ref())
                .and_then(|m| m.evidence(cue.text))
            {
                for word in evidence {
                    if let Some(information) = self.all.voice.subject_information(word) {
                        *pull.entry(word.clone()).or_default() += information;
                    }
                }
            }
            return pull;
        }
        in_mind(cue, recalled, 1e-9)
    }

    /// Replies to what `who` said, put together from the weights, with how
    /// well each hangs together, best first. The words in `recalled` are
    /// favoured. A reply that contradicts what the mind knows of itself is
    /// left out.
    pub fn speak(&self, cue: &Cue<'_>, recalled: &[Recalled], limit: usize) -> Vec<(f64, String)> {
        let pull = self.pull(cue, recalled);
        #[cfg(feature = "experimental-presence")]
        let mut pull = pull;
        #[cfg(feature = "experimental-presence")]
        if let Some(previous) = self.local.as_ref().and_then(|l| l.visitor_subject.as_ref()) {
            // Select search paths only. A topic is neither a fact nor a vote.
            let mut subject = previous.clone();
            subject.hear_whole(cue.text);
            for (word, strength) in subject.held() {
                if let Some(information) = self.all.voice.subject_information(word) {
                    *pull.entry(word.to_owned()).or_default() += strength * information;
                }
            }
        }
        #[cfg(feature = "experimental-presence")]
        if let Some((topic, _)) = self.local.as_ref().and_then(|l| l.prior_topic(cue.text)) {
            if let Some(information) = self.all.voice.subject_information(topic) {
                *pull.entry(topic.to_owned()).or_default() += information;
            }
        }
        self.speak_pulled(cue, &pull, limit)
    }

    /// A second search on the identical voice. Strengthen words tied to the
    /// speaker which the first set of drafts has missed, retaining all cues.
    #[cfg(feature = "experimental-deliberation")]
    pub fn reconsider(
        &self,
        cue: &Cue<'_>,
        recalled: &[Recalled],
        first: &[(f64, String)],
        limit: usize,
    ) -> Vec<(f64, String)> {
        let covered: std::collections::BTreeSet<_> =
            first.iter().flat_map(|(_, s)| tokenize(s)).collect();
        let mut pull = self.pull(cue, recalled);
        let mut changed = false;
        for r in recalled {
            if r.theirs && !covered.contains(&r.word) && r.strength > 0.0 {
                let p = pull.get_mut(&r.word).unwrap();
                *p += 6.0 * p.sqrt();
                changed = true;
            }
        }
        if !changed {
            return Vec::new();
        }
        self.speak_pulled(cue, &pull, limit)
    }

    fn speak_pulled(
        &self,
        cue: &Cue<'_>,
        pull: &HashMap<String, f64>,
        limit: usize,
    ) -> Vec<(f64, String)> {
        let moment = self.moment(cue, pull);
        #[cfg(feature = "experimental-presence")]
        let options = self.local.as_ref().and_then(|l| l.prior_options(cue.text));
        #[cfg(feature = "experimental-presence")]
        let focus = options
            .as_ref()
            .filter(|_| std::env::var_os("CLANKER_FOCUS_OPTIONS").is_some())
            .map(|(a, b)| [a.as_str(), b.as_str()]);
        #[cfg(feature = "experimental-presence")]
        let topic = self
            .local
            .as_ref()
            .filter(|l| l.focus_topic)
            .and_then(|l| l.prior_topic(cue.text))
            .map(|(word, _)| word);
        #[cfg(feature = "experimental-presence")]
        let mut out = match (
            focus,
            self.local.as_ref().and_then(|l| l.search_work),
            topic,
        ) {
            (None, None, None) => self.all.voice.speak(&moment, limit * 2),
            (focus, work, topic) => {
                self.all
                    .voice
                    .speak_with_focus(&moment, limit * 2, focus, work, topic)
            }
        };
        #[cfg(not(feature = "experimental-presence"))]
        let mut out = self.all.voice.speak(&moment, limit * 2);
        #[cfg(feature = "experimental-presence")]
        if let Some((a, b)) = &options {
            if std::env::var_os("CLANKER_TRACE_OPTIONS").is_some() {
                let words = [a.as_str(), b.as_str()];
                let seeds = self.all.voice.option_seeds(&moment, words, focus);
                let seen = words.map(|w| out.iter().any(|(_, s)| tokenize(s).any(|t| t == w)));
                // Two anonymous bit sets, in mention order. No utterance or identity.
                let bits = seeds
                    .into_iter()
                    .zip(seen)
                    .map(|(flags, found)| {
                        flags
                            .into_iter()
                            .chain([found])
                            .fold(0u8, |n, b| 2 * n + u8::from(b))
                    })
                    .collect::<Vec<_>>();
                eprintln!("option-stages {} {}", bits[0], bits[1]);
            }
        }
        out.retain(|(_, text)| {
            claims(text, &self.all.names).iter().all(|c| {
                c.owner == Owner::Listener
                    || self
                        .self_record(&c.thing)
                        .is_none_or(|f| f.value.eq_ignore_ascii_case(&c.value))
            })
        });
        out.truncate(limit);
        out
    }

    fn moment<'a>(&'a self, cue: &Cue<'a>, pull: &'a HashMap<String, f64>) -> Moment<'a> {
        Moment {
            text: cue.text,
            felt: cue.felt,
            earlier: cue.earlier,
            pull,
            own_name: self.self_record(NAME).map(|f| f.value.as_str()),
            names: &self.all.names,
        }
    }

    /// How well a finished reply to `cue` holds together, by its weakest join.
    pub fn holds(&self, cue: &Cue<'_>, reply: &str) -> f64 {
        let pull = HashMap::new();
        self.all.voice.holds(&self.moment(cue, &pull), reply)
    }

    /// How well the words and joins of a reply have gone over before: after
    /// anything, and beyond that after a remark with these words.
    pub fn taught(&self, cue: &Cue<'_>, reply: &str) -> [f64; 2] {
        let pull = HashMap::new();
        self.all.voice.taught(&self.moment(cue, &pull), reply)
    }

    /// How well the words of a reply suit the feeling of `cue`, by the
    /// feelings they have answered before.
    pub fn attuned(&self, cue: &Cue<'_>, reply: &str) -> f64 {
        let pull = HashMap::new();
        self.all.voice.attuned(&self.moment(cue, &pull), reply)
    }

    /// Learn from marks on several replies to one remark. `worth` is what
    /// each is worth by everything else that is weighed, and `rate` how much
    /// one lesson changes. Returns how much more, or less, often each should
    /// have been chosen. Call [`MemoryStore::settle`] when done.
    pub fn lesson(
        &mut self,
        cue: &Cue<'_>,
        drafts: &[Marked],
        worth: &[f64],
        rate: f64,
    ) -> Vec<f64> {
        let pull = HashMap::new();
        let moment = self.moment(cue, &pull);
        let (changes, moves) = self.all.voice.lesson(&moment, drafts, worth, rate);
        self.all.voice.learn(&changes, None);
        let words = self.all.voice.words();
        self.fresh.voice.learn(&changes, Some(words));
        moves
    }

    /// How worn a reply is: how often its most worn sentence would have come
    /// up by itself in everything heard, by logarithm.
    pub fn worn(&self, cue: &Cue<'_>, reply: &str) -> f64 {
        let pull = HashMap::new();
        self.all.voice.worn(&self.moment(cue, &pull), reply)
    }

    /// How far a reply is recited and not put together, from 0 to 1.
    pub fn recites(&self, cue: &Cue<'_>, reply: &str) -> f64 {
        let pull = HashMap::new();
        self.all.voice.recites(&self.moment(cue, &pull), reply)
    }

    /// How well a finished reply keeps to what the talk is about.
    pub fn keeps(&self, cue: &Cue<'_>, reply: &str) -> f64 {
        self.all.company.keeps(cue.subject, reply)
    }

    /// Experimental topic score that discounts a reply word's self-match and
    /// learned company bonus from the same word in the current remark.
    ///
    /// For reply words also present in `cue.text`, the score omits
    /// contributions from subject words also present in `cue.text`. The
    /// reply-word information denominator and all other reply-word scores
    /// stay the same, so earlier subject words and their learned ties can
    /// still support the reply. This is an opt-in ablation; [`Self::keeps`]
    /// and live reply choice are unchanged. Since a subject stores decayed
    /// word holds rather than separate line snapshots, a word present both
    /// before and in the current remark is discounted as a whole; its older
    /// hold cannot be separated from the current occurrence here.
    pub fn keeps_novel(&self, cue: &Cue<'_>, reply: &str) -> f64 {
        self.all.company.keeps_novel(cue.subject, cue.text, reply)
    }

    /// What a talk is about: the words on the mind with their share of it,
    /// the largest first.
    pub fn talk_about(&self, subject: &Subject) -> Vec<(String, f64)> {
        self.all.company.about(subject)
    }

    /// Ties between words that shared a talk.
    pub fn talk_ties(&self) -> usize {
        self.all.company.ties()
    }

    /// How well a finished reply answers `cue` as a whole.
    pub fn answering(&self, cue: &Cue<'_>, reply: &str) -> f64 {
        let pull = HashMap::new();
        self.all.voice.answering(&self.moment(cue, &pull), reply)
    }

    /// How likely `reply` is after `cue`, how likely after anything at all
    /// (both in log-likelihood), and over how many words.
    pub fn weigh(&self, cue: &Cue<'_>, recalled: &[Recalled], reply: &str) -> (f64, f64, usize) {
        let pull = self.pull(cue, recalled);
        self.all.voice.weigh(&self.moment(cue, &pull), reply)
    }

    /// Change how the voice weighs what it has counted.
    pub fn set_fluency(&mut self, fluency: Fluency) {
        self.all.voice.fluency = fluency;
    }

    /// How well a reply that reads as `reply` suits a remark that read as
    /// `remark`, going by how people have answered each other.
    pub fn suits(&self, remark: Vadugwi, reply: Vadugwi) -> f64 {
        self.all.manner.suits(remark, reply)
    }

    /// Everyone who has told the mind something.
    pub fn people(&self) -> impl Iterator<Item = &str> {
        self.all.people.keys().map(String::as_str)
    }

    /// How many remarks someone has made.
    pub fn remarks_by(&self, who: &str) -> u32 {
        self.all.people.get(who).map_or(0, |p| p.web.met())
    }

    /// What `who` tends to talk about: the words they use more than chance
    /// would have it, strongest first.
    pub fn about(&self, who: &str, limit: usize) -> Vec<(String, f64)> {
        let Some(person) = self.all.people.get(who) else {
            return Vec::new();
        };
        let mut out: Vec<(String, f64)> = person
            .web
            .words()
            .filter_map(|(w, n)| Some((w.to_owned(), self.lean(&person.web, w, n.count)?)))
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out.truncate(limit);
        out
    }

    /// Who this sounds like, likeliest first. With no face to go by, a
    /// person is known by the words they lean on. Two people with the same
    /// name are two ids here; their words tell them apart.
    pub fn recognise(&self, text: &str, limit: usize) -> Vec<(String, f64)> {
        let words: Vec<(String, WordId)> = tokenize(text)
            .filter_map(|w| self.all.web.id(&w).map(|id| (w, id)))
            .collect();
        let mut out: Vec<(String, f64)> = self
            .all
            .people
            .iter()
            .map(|(who, person)| {
                let score: f64 = words
                    .iter()
                    .filter_map(|(w, id)| {
                        let used = person.web.weight(person.web.id(w)?).count;
                        Some(self.lean(&person.web, w, used)? * self.all.web.information(*id))
                    })
                    .sum();
                (who.clone(), score)
            })
            .filter(|(_, score)| *score > 0.0)
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out.truncate(limit);
        out
    }

    /// Tie between a person and a word they used `used` times: the same
    /// chance-corrected measure that ties two words.
    fn lean(&self, theirs: &Web, word: &str, used: u32) -> Option<f64> {
        let web = &self.all.web;
        let pair = f64::from(theirs.met()) * f64::from(web.weight(web.id(word)?).count);
        let lean = (f64::from(used) - pair / f64::from(web.met().max(1))) / pair.max(1.0).sqrt();
        (lean > 0.0).then_some(lean)
    }
}

fn links(web: &Web, word: &str, mood: Option<Vadugwi>, limit: usize) -> Vec<Link> {
    let Some(id) = web.id(&word.to_lowercase()) else {
        return Vec::new();
    };
    let mut out: Vec<(f64, Link)> = web
        .associates(id, LINK_POOL.max(limit))
        .into_iter()
        .map(|(other, strength)| {
            let tie = web.tie_of(id, other);
            let feeling = tie.feeling();
            let fit = mood.map_or(1.0, |m| {
                (-feeling.distance_sq(m, &FEELING).sqrt() / FIT_SCALE).exp()
            });
            let link = Link {
                word: web.word(other).to_owned(),
                strength,
                feeling,
                shared: tie.count,
            };
            (strength * fit, link)
        })
        .collect();
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.word.cmp(&b.1.word)));
    out.into_iter().take(limit).map(|(_, link)| link).collect()
}

/// The words on the mind, from 0 to 1.
fn in_mind(cue: &Cue<'_>, recalled: &[Recalled], floor: f64) -> HashMap<String, f64> {
    let strongest = recalled.first().map_or(1.0, |r| r.strength).max(floor);
    let came = recalled
        .iter()
        .map(|r| (r.word.clone(), r.strength / strongest));
    came.chain(tokenize(cue.text).map(|w| (w, 1.0))).collect()
}

fn fresh_path(path: &Path) -> PathBuf {
    path.with_extension("fresh")
}

/// Written beside and renamed into place, so a crash leaves the old file or
/// the new one, and readable only by its owner.
fn save(path: &Path, settled: u32, weights: &Weights, durable: bool) -> io::Result<()> {
    let mut out = Pack(MAGIC.to_vec());
    out.0.push(b'0' + VERSION);
    out.u32(settled);
    weights.pack(&mut out);
    let hash = fnv1a64(&out.0);
    out.0.extend_from_slice(&hash.to_le_bytes());

    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".tmp");
    let tmp = path.with_file_name(name);
    let _ = fs::remove_file(&tmp);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    file.write_all(&out.0)?;
    if durable {
        file.sync_all()?;
    }
    fs::rename(&tmp, path)
}

fn load(path: &Path) -> Result<Option<(u32, Weights)>, OpenError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let damaged = || OpenError::Damaged(path.to_owned());
    let at = bytes.len().checked_sub(8).ok_or_else(damaged)?;
    let (body, hash) = bytes.split_at(at);
    let version = match body.strip_prefix(MAGIC) {
        Some(&[digit, ..]) if (OLDEST..=VERSION).contains(&digit.wrapping_sub(b'0')) => {
            digit - b'0'
        }
        _ => return Err(damaged()),
    };
    if fnv1a64(body).to_le_bytes() != hash {
        return Err(damaged());
    }
    let mut from = Unpack(&body[MAGIC.len() + 1..]);
    let settled = from.u32().ok_or_else(damaged)?;
    let weights = Weights::unpack(&mut from, version).ok_or_else(damaged)?;
    if !from.0.is_empty() {
        return Err(damaged());
    }
    Ok(Some((settled, weights)))
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

#[cfg(test)]
mod topic_tests {
    use super::*;

    #[test]
    fn word_associations_survive_without_training_the_voice() {
        let root = std::env::temp_dir().join(format!("clanker-voice-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("test.words");
        let mut store = MemoryStore::open(&path).unwrap();
        store.flush_each_write(false);
        let evidence = |s: &MemoryStore| {
            let mut data = Pack::default();
            s.all.voice.pack(&mut data);
            s.all.kinds.pack(&mut data);
            data.0
        };
        let neutral = Vadugwi::NEUTRAL;
        let reading = Reading::from(neutral);
        let empty = evidence(&store);
        for _ in 0..10 {
            store.read("My new bicycle is", &reading);
            store.read("I found my broken", &reading);
        }
        assert_eq!(evidence(&store), empty);
        assert!(store.entry("bicycle").is_some());
        for _ in 0..10 {
            store.read("My bicycle is blue.", &reading);
        }
        store.settle().unwrap();
        let trained = evidence(&store);
        assert_ne!(trained, empty);
        store.exclude_chat_examples();
        for n in 0..150 {
            let input = [
                "My bicycle is",
                "I saw the.",
                "A tall building is red.",
                "Yes!",
                "What did you find?",
                "We went…",
            ][n % 6];
            store
                .hear(
                    "person",
                    Some("Earlier."),
                    Some(("What color?", neutral)),
                    input,
                    &reading,
                    neutral,
                )
                .unwrap();
        }
        assert_eq!(evidence(&store), trained);
        let reopened = MemoryStore::open(&path).unwrap();
        assert_eq!(evidence(&reopened), trained);
        assert!(reopened.entry("building").is_some());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reflection_has_no_text_or_fragment_when_memory_has_no_settled_words() {
        let store = MemoryStore {
            path: PathBuf::new(),
            all: Weights::default(),
            fresh: Weights::default(),
            settled: 0,
            durable: false,
            accept_chat_examples: true,
            #[cfg(feature = "experimental-presence")]
            local: None,
        };
        let reflection = store.reflect(0);
        assert_eq!(reflection.checked, 0);
        assert_eq!(reflection.inferred, 0);
        assert_eq!(reflection.strength, 0.0);
        assert!(reflection.path.is_empty());
        assert!(reflection.fragment.is_empty());
    }

    #[test]
    fn keeps_novel_is_opt_in_and_does_not_abate_other_reply_words() {
        let mut store = MemoryStore {
            path: PathBuf::new(),
            all: Weights::default(),
            fresh: Weights::default(),
            settled: 0,
            durable: false,
            accept_chat_examples: true,
            #[cfg(feature = "experimental-presence")]
            local: None,
        };
        let talks: [&[&str]; 2] = [
            &["dinner tonight", "hungry for pasta", "pizza sounds good"],
            &["food would be nice", "pasta or pizza", "hungry already"],
        ];
        for _ in 0..20 {
            for talk in talks {
                let mut subject = Subject::default();
                for line in talk {
                    store.all.company.learn(&subject, line);
                    subject.hear(line);
                }
            }
        }
        let mut subject = Subject::default();
        for line in ["dinner pasta", "hungry for pasta", "pasta tonight"] {
            subject.hear(line);
        }
        let cue = Cue {
            text: "pasta tonight",
            felt: Vadugwi::default(),
            earlier: None,
            subject: &subject,
            state: Vadugwi::default(),
            target: Vadugwi::default(),
        };

        assert_eq!(
            store.keeps(&cue, "pasta"),
            store.all.company.keeps(&subject, "pasta")
        );
        assert!(store.keeps_novel(&cue, "pasta") < store.keeps(&cue, "pasta"));
        assert_eq!(
            store.keeps_novel(&cue, "hungry"),
            store.keeps(&cue, "hungry")
        );
    }
}
