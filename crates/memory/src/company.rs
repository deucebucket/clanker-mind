//! What a talk is about, and which words turn up in the same talk.
//!
//! A subject is seldom named twice. "Want to get some food?" and then "What
//! are you in the mood for?" is still about food, though nothing in the
//! second line says so. So the telling words of a talk stay on the mind and
//! fade, and each word is tied to those it has shared a talk with. The less
//! a new line says, the larger the share of what is on the mind that comes
//! from before it; a line with a subject of its own outweighs what was there.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::codec::{placed, places, Pack, Unpack};
use crate::web::is_small;

type Id = u32;

/// How much of its hold a word keeps with each line that goes by.
const HOLD: f64 = 0.85;
/// Hold below which a word has left the mind.
const GONE: f64 = 0.1;
/// Meetings that count for nothing, so that one chance meeting ties little.
const CHANCE: f64 = 4.0;
/// Pretended telling of a reply, so that one word does not make a subject.
const LITTLE: f64 = 6.0;
/// How much it counts that a reply says a word of the subject again, against
/// saying one that goes with it.
const AGAIN: f64 = 1.0;

/// Telling words taken from one line, and held on the mind at once. Each new
/// one is tied to all the others, so without a limit a stranger's long line
/// of odd words would cost the square of its length, for good.
const FROM_LINE: usize = 32;
const IN_MIND: usize = 64;
/// Bound each idle reflection to a small slice of the graph.
const REFLECT_NEIGHBORS: usize = 8;
const REFLECT_FOCI: usize = 8;
const DREAM_SEEDS: usize = 32;

/// The first [`FROM_LINE`] telling words of a text, each once.
fn telling(text: &str) -> BTreeSet<String> {
    let words = text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'));
    let mut out = BTreeSet::new();
    for word in words {
        let word = word.to_lowercase().replace('\u{2019}', "'");
        let word = word.trim_matches('\'');
        if out.len() == FROM_LINE {
            break;
        }
        if !word.is_empty() && !is_small(word) {
            out.insert(word.to_owned());
        }
    }
    out
}

/// The words on the mind in one talk, and how firmly: 1 when just said. Words
/// only, held while the talk lasts and never written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Subject(BTreeMap<String, f64>);

impl Subject {
    /// Take in a line, whoever said it.
    pub fn hear(&mut self, text: &str) {
        self.0.values_mut().for_each(|hold| *hold *= HOLD);
        self.0.retain(|_, hold| *hold >= GONE);
        self.0.extend(telling(text).into_iter().map(|w| (w, 1.0)));
        if self.0.len() > IN_MIND {
            let kept = self.held().into_iter().take(IN_MIND);
            self.0 = kept.map(|(w, hold)| (w.to_owned(), hold)).collect();
        }
    }

    /// The words on the mind, the firmest first.
    pub fn held(&self) -> Vec<(&str, f64)> {
        let mut out: Vec<_> = self.0.iter().map(|(w, &x)| (w.as_str(), x)).collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        out
    }
}

/// Which words have shared a talk, and how often.
#[derive(Clone, Default)]
pub(crate) struct Company {
    ids: HashMap<String, Id>,
    words: Vec<String>,
    /// Times each word came into a talk, and all of them together.
    came: Vec<u32>,
    comings: u64,
    /// Times each word met any other, kept whole when rare ties fade.
    met: Vec<u32>,
    meetings: u64,
    with: Vec<BTreeMap<Id, u32>>,
}

impl Company {
    /// Inspect a bounded, rotating slice of two-link paths. A target counts
    /// only when at least two different middle words support it and there is
    /// no direct tie from the focus word. Strength adds the products of the
    /// two learned link strengths, so multiple independent routes matter.
    pub fn reflect(&self, fresh: &Company, tick: u64) -> (usize, usize, f64, Vec<String>) {
        self.reflect_window(fresh, tick, None)
    }

    /// Explore only paths beginning at one settled word. Both ties in each
    /// path must have settled weight; fresh counts are subtracted before any
    /// strength is considered.
    pub(crate) fn reflect_from(
        &self,
        fresh: &Company,
        tick: u64,
        seed: &str,
    ) -> (usize, usize, f64, Vec<String>) {
        let seed = seed.to_lowercase();
        let Some(&source) = self.ids.get(&seed) else {
            return (0, 0, 0.0, Vec::new());
        };
        let source = source as usize;
        if !self.reflect_word(source, fresh) || self.with[source].is_empty() {
            return (0, 0, 0.0, Vec::new());
        }

        self.reflect_window(fresh, tick, Some(source))
    }

    fn reflect_window(
        &self,
        fresh: &Company,
        tick: u64,
        seed: Option<usize>,
    ) -> (usize, usize, f64, Vec<String>) {
        if self.words.is_empty() {
            return (0, 0, 0.0, Vec::new());
        }
        let mut checked = 0;
        let len = self.words.len();
        let first_source = seed.unwrap_or((tick.wrapping_mul(7919) % len as u64) as usize);
        let phase = if seed.is_some() {
            (tick % len as u64) as usize
        } else {
            (tick / len as u64) as usize
        };
        let mut inferred = 0;
        let mut strongest = 0.0f64;
        let mut strongest_path = Vec::new();
        let mut fallback = 0.0f64;
        let mut fallback_path = Vec::new();
        // Spread probes across the vocabulary. Skip rare starting points
        // without letting a sparse graph turn into an unbounded search.
        let mut focused = 0;
        let probes = if seed.is_some() { 1 } else { len.min(64) };
        for offset in 0..probes {
            let source = (first_source + offset * (len / 64).max(1)) % len;
            if !self.reflect_word(source, fresh) {
                continue;
            }
            if focused == REFLECT_FOCI {
                break;
            }
            focused += 1;
            let first = &self.with[source];
            let start = (phase.wrapping_add(offset) % len) as Id;
            let middles = first
                .range(start..)
                .chain(first.range(..start))
                .take(REFLECT_NEIGHBORS);
            let mut support: BTreeMap<Id, BTreeMap<Id, f64>> = BTreeMap::new();
            for (&middle, &first_count) in middles {
                if middle as usize == source || !self.reflect_word(middle as usize, fresh) {
                    continue;
                }
                let second = &self.with[middle as usize];
                if second.is_empty() {
                    continue;
                }
                let second_start = (phase.wrapping_add(middle as usize) % len) as Id;
                let first_count = first_count
                    .saturating_sub(fresh.link(&self.words[source], &self.words[middle as usize]));
                if first_count == 0 {
                    continue;
                }
                let first_strength = self.closeness(source as Id, middle, first_count);
                for (&target, &second_count) in second
                    .range(second_start..)
                    .chain(second.range(..second_start))
                    .take(REFLECT_NEIGHBORS)
                {
                    checked += 1;
                    if target == middle
                        || target == source as Id
                        || !self.reflect_word(target as usize, fresh)
                    {
                        continue;
                    }
                    let second_count = second_count.saturating_sub(
                        fresh.link(&self.words[middle as usize], &self.words[target as usize]),
                    );
                    if second_count == 0 {
                        continue;
                    }
                    let strength = first_strength * self.closeness(middle, target, second_count);
                    if strength > 0.0 {
                        if strength > fallback {
                            fallback = strength;
                            fallback_path = vec![source, middle as usize, target as usize]
                                .into_iter()
                                .map(|id| self.words[id].clone())
                                .collect();
                        }
                        support.entry(target).or_default().insert(middle, strength);
                    }
                }
            }
            for (target, paths) in support {
                if paths.len() >= 2
                    && first.get(&target).copied().unwrap_or(0)
                        <= fresh.link(&self.words[source], &self.words[target as usize])
                {
                    inferred += 1;
                    let combined = paths.values().sum::<f64>();
                    if combined > strongest {
                        strongest = combined;
                        let middle = paths
                            .iter()
                            .max_by(|a, b| a.1.total_cmp(b.1))
                            .map(|(&id, _)| id)
                            .unwrap();
                        strongest_path = vec![source, middle as usize, target as usize]
                            .into_iter()
                            .map(|id| self.words[id].clone())
                            .collect();
                    }
                }
            }
        }
        if strongest_path.is_empty() {
            strongest_path = fallback_path;
        }
        (checked, inferred, strongest, strongest_path)
    }

    /// Pick a bounded, rotating sample of fresh words that have also become
    /// common in settled memory. Fresh-only vocabulary is never returned.
    pub(crate) fn dream_seed(&self, fresh: &Company, tick: u64) -> Option<String> {
        let len = fresh.words.len();
        if len == 0 {
            return None;
        }
        let start = (tick % len as u64) as usize;
        let mut candidates = Vec::new();
        for offset in 0..len.min(DREAM_SEEDS) {
            let id = (start + offset) % len;
            if fresh.came[id] < 2 || !self.reflect_word_for_word(&fresh.words[id], fresh) {
                continue;
            }
            candidates.push(fresh.words[id].clone());
        }
        if candidates.is_empty() {
            None
        } else {
            let slot = ((tick / len as u64) as usize) % candidates.len();
            Some(candidates[slot].clone())
        }
    }

    pub(crate) fn cue_key(&self, word: &str) -> Option<u64> {
        let id = *self.ids.get(word)?;
        // An index may be reused after a vocabulary rebuild. The tag
        // detects accidental remapping, it is not an authentication check.
        let tag = word.bytes().fold(2166136261u32, |a, b| {
            (a ^ u32::from(b)).wrapping_mul(16777619)
        });
        Some(u64::from(tag) << 32 | u64::from(id))
    }

    pub(crate) fn cue_word(&self, key: u64, fresh: &Company) -> Option<String> {
        let id = key as u32 as usize;
        let word = self.words.get(id)?;
        (self.cue_key(word)? == key && self.reflect_word(id, fresh)).then(|| word.clone())
    }

    fn reflect_word_for_word(&self, word: &str, fresh: &Company) -> bool {
        self.ids
            .get(word)
            .is_some_and(|&id| self.reflect_word(id as usize, fresh))
    }

    /// Settled co-occurrence counts for the two edges in a reflection path.
    /// Malformed paths and missing ties return zero counts.
    pub(crate) fn settled_links(&self, path: &[String], fresh: &Company) -> [u32; 2] {
        if path.len() != 3 {
            return [0, 0];
        }
        [
            self.link(&path[0], &path[1])
                .saturating_sub(fresh.link(&path[0], &path[1])),
            self.link(&path[1], &path[2])
                .saturating_sub(fresh.link(&path[1], &path[2])),
        ]
    }

    fn link(&self, a: &str, b: &str) -> u32 {
        self.ids
            .get(a)
            .and_then(|&i| self.with[i as usize].get(self.ids.get(b)?))
            .copied()
            .unwrap_or(0)
    }

    fn reflect_word(&self, id: usize, fresh: &Company) -> bool {
        let word = &self.words[id];
        if word.len() > 48 || word.chars().count() < 2 || !word.chars().all(char::is_alphabetic) {
            return false;
        }
        let fresh_count = fresh
            .ids
            .get(word)
            .map_or(0, |&fresh_id| fresh.came[fresh_id as usize]);
        self.came[id].saturating_sub(fresh_count) >= 20
    }

    fn intern(&mut self, word: &str) -> Id {
        if let Some(&id) = self.ids.get(word) {
            return id;
        }
        let id = self.words.len() as Id;
        self.ids.insert(word.to_owned(), id);
        self.words.push(word.to_owned());
        self.came.push(0);
        self.met.push(0);
        self.with.push(BTreeMap::new());
        id
    }

    fn tie(&mut self, a: Id, b: Id, n: u32) {
        *self.with[a as usize].entry(b).or_default() += n;
        *self.with[b as usize].entry(a).or_default() += n;
    }

    /// Learn a line of a talk about `subject`, before the subject takes it in.
    /// A word meets the others when it comes up, not each time it is said.
    pub fn learn(&mut self, subject: &Subject, text: &str) {
        let new: Vec<Id> = telling(text)
            .iter()
            .filter(|w| !subject.0.contains_key(*w))
            .map(|w| self.intern(w))
            .collect();
        let held: Vec<Id> = subject.0.keys().map(|w| self.intern(w)).collect();
        for (n, &a) in new.iter().enumerate() {
            self.came[a as usize] += 1;
            self.comings += 1;
            for &b in held.iter().chain(&new[..n]) {
                self.tie(a, b, 1);
                self.met[a as usize] += 1;
                self.met[b as usize] += 1;
                self.meetings += 2;
            }
        }
    }

    /// How much a word says about what a talk is about: little if it comes up
    /// in every talk.
    fn tells(&self, id: Id) -> f64 {
        let came = f64::from(self.came[id as usize].max(1));
        (self.comings.max(1) as f64 / came).ln().max(0.0)
    }

    /// How much oftener than by chance two words share a talk, by logarithm.
    fn closeness(&self, a: Id, b: Id, n: u32) -> f64 {
        let chance = f64::from(self.met[a as usize]) * f64::from(self.met[b as usize]);
        let n = f64::from(n);
        let over = (n * self.meetings as f64 / chance.max(1.0)).ln();
        over.max(0.0) * n / (n + CHANCE)
    }

    /// The words of a subject it knows, weighed so that they come to 1.
    fn minded(&self, subject: &Subject) -> Vec<(Id, f64)> {
        let known = subject.0.iter();
        let mut out: Vec<(Id, f64)> = known
            .filter_map(|(w, hold)| self.ids.get(w).map(|&id| (id, hold * self.tells(id))))
            .collect();
        let all = out.iter().map(|x| x.1).sum::<f64>().max(1e-9);
        out.iter_mut().for_each(|x| x.1 /= all);
        out
    }

    /// What a talk is about: the words on the mind with their share of it,
    /// the largest first.
    pub fn about(&self, subject: &Subject) -> Vec<(String, f64)> {
        let minded = self.minded(subject).into_iter();
        let mut out: Vec<_> = minded
            .map(|(id, share)| (self.words[id as usize].clone(), share))
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out
    }

    /// How well a reply keeps to a subject: how close its telling words are to
    /// what is on the mind.
    pub fn keeps(&self, subject: &Subject, text: &str) -> f64 {
        self.keeps_without(subject, text, &BTreeSet::new())
    }

    /// How well a reply keeps to the subject, discounting the part of the
    /// subject score that comes from words in the current remark when the
    /// reply repeats those words.
    ///
    /// The current remark's words are still allowed to support other reply
    /// words. For a repeated reply word, only subject words also present in
    /// the current remark are omitted: both the direct match and the learned
    /// company bonus from that remark are ablated. Older subject words and
    /// their learned ties remain in the score. The normal `LITTLE` prior and
    /// reply information denominator are unchanged.
    pub fn keeps_novel(&self, subject: &Subject, current: &str, reply: &str) -> f64 {
        let current = telling(current);
        self.keeps_without(subject, reply, &current)
    }

    fn keeps_without(
        &self,
        subject: &Subject,
        text: &str,
        repeated_source: &BTreeSet<String>,
    ) -> f64 {
        let minded = self.minded(subject);
        let (mut sum, mut says) = (0.0, LITTLE);
        for word in telling(text) {
            let Some(&id) = self.ids.get(&word) else {
                continue;
            };
            let discount_current = repeated_source.contains(&word);
            let close: f64 = minded
                .iter()
                .map(|&(held, share)| {
                    if discount_current && repeated_source.contains(&self.words[held as usize]) {
                        return 0.0;
                    }
                    share
                        * if held == id {
                            AGAIN
                        } else {
                            let n = self.with[held as usize].get(&id).copied();
                            n.map_or(0.0, |n| self.closeness(held, id, n))
                        }
                })
                .sum();
            let tells = self.tells(id);
            sum += tells * close;
            says += tells;
        }
        sum / says
    }

    /// Let go of ties met fewer than `least` times.
    pub fn fade(&mut self, least: u32) {
        let thin = |with: &mut BTreeMap<Id, u32>| with.retain(|_, n| *n >= least);
        self.with.iter_mut().for_each(thin);
    }

    /// Ties held.
    pub fn ties(&self) -> usize {
        self.with.iter().map(BTreeMap::len).sum::<usize>() / 2
    }

    pub fn absorb(&mut self, other: &Company) {
        let ids: Vec<Id> = other.words.iter().map(|w| self.intern(w)).collect();
        for (n, &id) in ids.iter().enumerate() {
            self.came[id as usize] += other.came[n];
            self.met[id as usize] += other.met[n];
            for (&b, &count) in other.with[n].range(n as Id..) {
                self.tie(id, ids[b as usize], count);
            }
        }
        self.comings += other.comings;
        self.meetings += other.meetings;
    }

    /// Number the words by the alphabet, so that their order tells nothing of
    /// what was heard.
    pub fn put_in_order(&mut self) {
        let Some(to) = places(&self.words, 0) else {
            return;
        };
        self.words = placed(std::mem::take(&mut self.words), &to);
        self.came = placed(std::mem::take(&mut self.came), &to);
        self.met = placed(std::mem::take(&mut self.met), &to);
        self.ids.values_mut().for_each(|id| *id = to[*id as usize]);
        self.with = placed(std::mem::take(&mut self.with), &to);
        for with in &mut self.with {
            let ties = std::mem::take(with).into_iter();
            *with = ties.map(|(b, n)| (to[b as usize], n)).collect();
        }
    }

    pub fn pack(&self, out: &mut Pack) {
        out.u32(self.words.len() as u32);
        for (n, word) in self.words.iter().enumerate() {
            out.text(word);
            out.u32(self.came[n]);
            out.u32(self.met[n]);
        }
        for (n, with) in self.with.iter().enumerate() {
            let later = with.range(n as Id..);
            out.u32(later.clone().count() as u32);
            for (&b, &count) in later {
                out.u32(b);
                out.u32(count);
            }
        }
    }

    pub fn unpack(from: &mut Unpack<'_>) -> Option<Self> {
        let mut out = Self::default();
        let words = from.u32()?;
        for n in 0..words {
            if out.intern(&from.text()?) != n {
                return None;
            }
            (out.came[n as usize], out.met[n as usize]) = (from.u32()?, from.u32()?);
            out.comings += u64::from(out.came[n as usize]);
            out.meetings += u64::from(out.met[n as usize]);
        }
        for a in 0..words {
            for _ in 0..from.u32()? {
                let (b, count) = (from.u32()?, from.u32()?);
                if b <= a || b >= words {
                    return None;
                }
                out.tie(a, b, count);
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn talks(company: &mut Company, talks: &[&[&str]], times: usize) {
        for _ in 0..times {
            for talk in talks {
                let mut subject = Subject::default();
                for line in *talk {
                    company.learn(&subject, line);
                    subject.hear(line);
                }
            }
        }
    }

    fn taught() -> Company {
        let mut company = Company::default();
        let all: [&[&str]; 4] = [
            &["dinner tonight?", "hungry for pasta", "a pizza sounds good"],
            &["food would be nice", "pasta or pizza", "hungry already"],
            &["the movie was funny", "a comedy", "the actor was good"],
            &["the cinema tonight?", "a comedy, a funny movie", "nice"],
        ];
        talks(&mut company, &all, 20);
        company
    }

    #[test]
    fn a_vague_line_takes_its_subject_from_before() {
        let company = taught();
        for (before, fits, not) in [
            ("we could get food", "a pizza", "a comedy"),
            ("we could see a movie", "a comedy", "a pizza"),
        ] {
            let mut subject = Subject::default();
            subject.hear(before);
            subject.hear("what are you in the mood for?");
            assert!(company.keeps(&subject, fits) > company.keeps(&subject, not));
        }
    }

    #[test]
    fn a_line_with_its_own_subject_moves_the_talk_on() {
        let company = taught();
        let mut subject = Subject::default();
        for line in ["dinner", "pasta", "pizza"] {
            subject.hear(line);
        }
        assert!(company.keeps(&subject, "hungry") > company.keeps(&subject, "actor"));
        for line in ["the cinema", "a funny movie", "a comedy"] {
            subject.hear(line);
        }
        assert!(company.keeps(&subject, "actor") > company.keeps(&subject, "hungry"));
    }

    #[test]
    fn novel_score_abates_only_repeated_words_from_the_current_line() {
        let company = taught();
        let mut subject = Subject::default();
        for line in ["dinner pasta", "hungry for pasta", "pasta tonight"] {
            subject.hear(line);
        }

        let ordinary = company.keeps(&subject, "pasta");
        let novel = company.keeps_novel(&subject, "pasta tonight", "pasta");
        assert!(
            novel < ordinary,
            "{novel} should omit the current-line match"
        );

        // A reply word absent from the current remark keeps its full score.
        assert_eq!(
            company.keeps(&subject, "hungry"),
            company.keeps_novel(&subject, "pasta tonight", "hungry")
        );
    }

    #[test]
    fn it_comes_back_from_a_file_the_same_and_never_from_a_damaged_one() {
        let company = taught();
        let mut out = Pack(Vec::new());
        company.pack(&mut out);
        let back = Company::unpack(&mut Unpack(&out.0)).unwrap();
        let mut again = Pack(Vec::new());
        back.pack(&mut again);
        assert_eq!(out.0, again.0);
        assert_eq!(company.meetings, back.meetings);
        for cut in 0..out.0.len() {
            assert!(Company::unpack(&mut Unpack(&out.0[..cut])).is_none());
        }
    }

    #[test]
    fn learning_apart_and_joining_is_learning_together() {
        let all: [&[&str]; 2] = [&["tea and cake", "more tea"], &["cake", "a party"]];
        let (mut one, mut two, mut both) = Default::default();
        talks(&mut one, &all[..1], 3);
        talks(&mut two, &all[1..], 5);
        talks(&mut both, &all[..1], 3);
        talks(&mut both, &all[1..], 5);
        Company::absorb(&mut one, &two);
        let (mut a, mut b) = (Pack(Vec::new()), Pack(Vec::new()));
        one.pack(&mut a);
        Company::pack(&both, &mut b);
        assert_eq!(a.0, b.0);
    }

    #[test]
    fn a_flood_of_odd_words_costs_only_so_much() {
        let mut company = Company::default();
        let mut subject = Subject::default();
        for line in 0..50 {
            let flood: String = (0..5000).map(|n| format!("odd{line}x{n} ")).collect();
            company.learn(&subject, &flood);
            subject.hear(&flood);
            assert!(subject.held().len() <= IN_MIND);
        }
        assert!(company.ties() <= 50 * FROM_LINE * (IN_MIND + FROM_LINE));
        assert_eq!(company.words.len(), 50 * FROM_LINE);
    }

    #[test]
    fn a_word_leaves_the_mind_unless_it_comes_up_again() {
        let mut subject = Subject::default();
        subject.hear("spaghetti");
        for _ in 0..14 {
            subject.hear("and you?");
        }
        assert_eq!(subject.held().len(), 1);
        subject.hear("and you?");
        assert!(subject.held().is_empty());
    }

    #[test]
    fn reflection_needs_two_distinct_weighted_routes_and_ignores_direct_ties() {
        let mut company = Company::default();
        for _ in 0..20 {
            for line in [
                "alpha bridgeone",
                "alpha bridgetwo",
                "bridgeone omega",
                "bridgetwo omega",
            ] {
                company.learn(&Subject::default(), line);
            }
        }
        let fresh = Company::default();
        let before = company.ties();
        let (checked, inferred, strength, path) = company.reflect(&fresh, 0);
        assert!(checked > 0);
        assert!(inferred > 0, "omega has two independent middle words");
        assert!(strength > 0.0);
        assert_eq!(path.len(), 3);
        assert_eq!(path[0], "alpha");
        assert_eq!(path[2], "omega");
        assert_eq!(company.ties(), before, "reflection does not mutate memory");

        let mut direct = Company::default();
        for _ in 0..20 {
            for line in ["alpha middle", "middle omega", "alpha omega"] {
                direct.learn(&Subject::default(), line);
            }
        }
        let (_, inferred, _, path) = direct.reflect(&fresh, 0);
        assert_eq!(inferred, 0, "a direct association is not an inference");
        assert_eq!(path, ["alpha", "middle", "omega"].map(str::to_owned));
    }

    #[test]
    fn reflection_on_empty_and_unconnected_memory_is_zero() {
        let company = Company::default();
        assert_eq!(company.reflect(&Company::default(), 0), (0, 0, 0.0, vec![]));

        let mut company = Company::default();
        company.learn(&Subject::default(), "soloword");
        assert_eq!(company.reflect(&Company::default(), 0), (0, 0, 0.0, vec![]));
    }

    #[test]
    fn reflection_rotates_its_bounded_window_and_only_returns_common_words() {
        let mut company = Company::default();
        for n in 0..32 {
            let word = format!(
                "bridge{}{}",
                char::from(b'a' + n / 26),
                char::from(b'a' + n % 26)
            );
            company.learn(&Subject::default(), &format!("alpha {word}"));
        }
        for _ in 0..20 {
            for n in 0..16 {
                let word = format!(
                    "bridge{}{}",
                    char::from(b'a' + n / 26),
                    char::from(b'a' + n % 26)
                );
                company.learn(&Subject::default(), &format!("{word} targeta"));
            }
            for n in 16..32 {
                let word = format!(
                    "bridge{}{}",
                    char::from(b'a' + n / 26),
                    char::from(b'a' + n % 26)
                );
                company.learn(&Subject::default(), &format!("{word} targetb"));
            }
        }
        // Add background mass so both halves of the path have positive
        // association relative to chance, even for the frequent hub.
        for _ in 0..2000 {
            company.learn(&Subject::default(), "unrelated background");
        }
        let fresh = Company::default();
        let first = company.reflect(&fresh, 0);
        let later = company.reflect(&fresh, 16 * company.words.len() as u64);
        assert!(first.0 <= REFLECT_FOCI * REFLECT_NEIGHBORS * REFLECT_NEIGHBORS);
        assert!(later.0 <= REFLECT_FOCI * REFLECT_NEIGHBORS * REFLECT_NEIGHBORS);
        assert_eq!(first.3[0], "alpha");
        assert_eq!(later.3[0], "alpha");
        assert_ne!(first.3[2], later.3[2], "later turns inspect a new window");
        assert!(first
            .3
            .iter()
            .chain(&later.3)
            .all(|word| { word.chars().count() >= 2 && word.chars().all(char::is_alphabetic) }));
    }

    #[test]
    fn seeded_reflection_stays_connected_rotates_and_has_a_fixed_work_bound() {
        let mut company = Company::default();
        for n in 0..32 {
            let word = format!(
                "bridge{}{}",
                char::from(b'a' + n / 26),
                char::from(b'a' + n % 26)
            );
            company.learn(&Subject::default(), &format!("alpha {word}"));
        }
        for _ in 0..20 {
            for n in 0..16 {
                let word = format!(
                    "bridge{}{}",
                    char::from(b'a' + n / 26),
                    char::from(b'a' + n % 26)
                );
                company.learn(&Subject::default(), &format!("{word} targeta"));
            }
            for n in 16..32 {
                let word = format!(
                    "bridge{}{}",
                    char::from(b'a' + n / 26),
                    char::from(b'a' + n % 26)
                );
                company.learn(&Subject::default(), &format!("{word} targetb"));
            }
        }
        for _ in 0..2000 {
            company.learn(&Subject::default(), "unrelated background");
        }
        let fresh = Company::default();
        let first = company.reflect_from(&fresh, 0, "alpha");
        assert_eq!(first, company.reflect_from(&fresh, 0, "alpha"));
        let later = company.reflect_from(&fresh, 17, "alpha");
        assert!(first.0 <= REFLECT_NEIGHBORS * REFLECT_NEIGHBORS);
        assert!(later.0 <= REFLECT_NEIGHBORS * REFLECT_NEIGHBORS);
        assert!(first.2 > 0.0 && later.2 > 0.0);
        assert_eq!(first.3[0], "alpha");
        assert_eq!(later.3[0], "alpha");
        assert_ne!(first.3[2], later.3[2], "seeded windows rotate by tick");
        assert!(first.3[1] != first.3[2] && later.3[1] != later.3[2]);
        assert!(company
            .settled_links(&first.3, &fresh)
            .iter()
            .all(|&n| n > 0));
    }

    #[test]
    fn seeded_reflection_rejects_unknown_rare_and_fresh_only_edges() {
        let mut company = Company::default();
        for _ in 0..20 {
            company.learn(&Subject::default(), "alpha supporta");
            company.learn(&Subject::default(), "middle supportm");
            company.learn(&Subject::default(), "target supportt");
        }
        company.learn(&Subject::default(), "rare");
        company.learn(&Subject::default(), "alpha middle");
        company.learn(&Subject::default(), "middle target");
        let mut fresh = Company::default();
        fresh.learn(&Subject::default(), "alpha middle");
        fresh.learn(&Subject::default(), "middle target");
        assert!(company.reflect_from(&fresh, 0, "unknown").3.is_empty());
        assert!(company.reflect_from(&fresh, 0, "rare").3.is_empty());
        assert!(company.reflect_from(&fresh, 0, "alpha").3.is_empty());
    }

    #[test]
    fn dream_seed_requires_settled_commonality_and_two_fresh_mentions() {
        let mut company = Company::default();
        for _ in 0..20 {
            company.learn(&Subject::default(), "alpha background");
        }
        let mut fresh = Company::default();
        fresh.learn(&Subject::default(), "alpha newcomer");
        fresh.learn(&Subject::default(), "alpha newcomer");
        company.learn(&Subject::default(), "alpha newcomer");
        company.learn(&Subject::default(), "alpha newcomer");
        assert_eq!(company.dream_seed(&fresh, 0).as_deref(), Some("alpha"));

        let mut one_mention = Company::default();
        one_mention.learn(&Subject::default(), "alpha newcomer");
        assert_eq!(company.dream_seed(&one_mention, 0), None);

        let mut only_new = Company::default();
        for _ in 0..2 {
            only_new.learn(&Subject::default(), "newcomer novelty");
        }
        assert_eq!(company.dream_seed(&only_new, 0), None);
    }
}
