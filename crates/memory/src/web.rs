//! The word web: which words keep company, how strongly, and how it felt.
//!
//! Nothing here can give a sentence back. A sentence adds one to the weight
//! of each of its words and of each pair of them, along with how it read,
//! and is gone.

use std::collections::HashMap;

use clanker_vadugwi::{Raw, Vadugwi};

use crate::codec::{placed, places, Pack, Unpack};

pub(crate) type WordId = u32;

/// How often something was met, and the sum of how it read each time.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Weight {
    pub count: u32,
    pub felt: [f32; 7],
}

impl Weight {
    fn add(&mut self, other: &Weight) {
        self.count += other.count;
        for (sum, x) in self.felt.iter_mut().zip(other.felt) {
            *sum += x;
        }
    }

    pub fn feeling(&self) -> Vadugwi {
        let mean: Raw = self
            .felt
            .map(|x| f64::from(x) / f64::from(self.count.max(1)));
        Vadugwi::from_raw(&mean)
    }

    fn pack(&self, out: &mut Pack) {
        out.u32(self.count);
        out.f32s(&self.felt);
    }

    fn unpack(from: &mut Unpack<'_>) -> Option<Self> {
        Some(Self {
            count: from.u32()?,
            felt: from.f32s()?,
        })
    }
}

#[derive(Default)]
pub(crate) struct Web {
    ids: HashMap<String, WordId>,
    words: Vec<String>,
    /// How many sentences have passed through.
    met: u32,
    weights: Vec<Weight>,
    /// For each pair of words met together, lower id first.
    ties: HashMap<(WordId, WordId), Weight>,
    /// For each word, the words it is tied to.
    tied: Vec<Vec<WordId>>,
}

/// Times a word must be met before it tips from heard into understood, and
/// its ties to other words start to be followed.
pub(crate) const TIP_WEIGHT: u32 = 8;
/// Words of one sentence tied to one another; the rest of a very long
/// sentence is not one moment.
const TIED_AT_ONCE: usize = 24;

/// Words that hold a sentence together without saying what it is about.
/// They are left out of the web: "the" has been in the room for everything,
/// so it would tie every word to every other. The voice, which is about how
/// words follow one another, does learn them.
const FUNCTION_WORDS: &[&str] = &[
    "a", "about", "after", "again", "all", "also", "am", "an", "and", "any", "are", "as", "at",
    "back", "be", "because", "been", "before", "being", "but", "by", "can", "could", "did", "do",
    "does", "doing", "down", "for", "from", "had", "has", "have", "having", "he", "her", "here",
    "hers", "him", "his", "how", "i", "if", "in", "into", "is", "it", "its", "just", "me", "my",
    "no", "nor", "not", "of", "off", "on", "or", "our", "out", "over", "she", "so", "some", "than",
    "that", "the", "their", "them", "then", "there", "these", "they", "this", "those", "to", "too",
    "up", "us", "very", "was", "we", "were", "what", "when", "where", "which", "while", "who",
    "why", "will", "with", "would", "you", "your",
];

/// Whether a word only holds others together.
pub fn is_small(word: &str) -> bool {
    FUNCTION_WORDS.binary_search(&word).is_ok()
}

/// The content words of a text: lowercased runs of letters, digits and
/// apostrophes, minus function words.
pub(crate) fn tokenize(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .map(|w| w.replace('\u{2019}', "'").trim_matches('\'').to_lowercase())
        .filter(|w| !w.is_empty() && !is_small(w))
}

impl Web {
    /// Learn the company the words of a sentence keep.
    pub fn learn(&mut self, text: &str, felt: Vadugwi) {
        let one = Weight {
            count: 1,
            felt: felt.to_raw().map(|x| x as f32),
        };
        #[cfg(feature = "experimental-long-web")]
        let words = {
            let mut ids: Vec<_> = tokenize(text).map(|w| self.intern(w)).collect();
            if ids.len() > TIED_AT_ONCE {
                self.met += 1;
                let mut seen = std::collections::HashSet::new();
                let mut pairs = std::collections::HashSet::new();
                for (i, &a) in ids.iter().enumerate() {
                    if seen.insert(a) {
                        self.weights[a as usize].add(&one);
                    }
                    for &b in &ids[i.saturating_sub(TIED_AT_ONCE - 1)..i] {
                        let key = (a.min(b), a.max(b));
                        if a != b && pairs.insert(key) {
                            self.tie(key.0, key.1, &one);
                        }
                    }
                }
                return;
            }
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        #[cfg(not(feature = "experimental-long-web"))]
        let words = self.distinct(text);
        self.met += 1;
        for (n, &a) in words.iter().enumerate() {
            self.weights[a as usize].add(&one);
            for &b in &words[n + 1..] {
                self.tie(a, b, &one);
            }
        }
    }

    /// Tie what was just said to what the same person said before it, with
    /// how things stand now: "it split" and then "I fixed it" leaves the
    /// split tied to the fixing, and to how that felt.
    pub fn follow(&mut self, before: &str, text: &str, felt: Vadugwi) {
        let one = Weight {
            count: 1,
            felt: felt.to_raw().map(|x| x as f32),
        };
        #[cfg(not(feature = "experimental-long-web"))]
        let earlier = self.distinct(before);
        #[cfg(feature = "experimental-long-web")]
        let earlier = {
            // A fresh delta may be empty immediately after settlement.
            // Intern prior endpoints there too or those cross-turn edges
            // disappear when the delta is reloaded into the settled bank.
            let words: Vec<_> = tokenize(before).collect();
            let mut ids: Vec<_> = words
                .into_iter()
                .rev()
                .take(TIED_AT_ONCE)
                .map(|w| self.intern(w))
                .collect();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        let now = self.distinct(text);
        for &a in &earlier {
            for &b in &now {
                if a != b && !(earlier.contains(&b) && now.contains(&a)) {
                    self.tie(a.min(b), a.max(b), &one);
                }
            }
        }
    }

    fn distinct(&mut self, text: &str) -> Vec<WordId> {
        let mut words: Vec<WordId> = tokenize(text)
            .take(TIED_AT_ONCE)
            .map(|w| self.intern(w))
            .collect();
        words.sort_unstable();
        words.dedup();
        words
    }

    fn tie(&mut self, a: WordId, b: WordId, weight: &Weight) {
        let tie = self.ties.entry((a, b)).or_default();
        if tie.count == 0 {
            self.tied[a as usize].push(b);
            self.tied[b as usize].push(a);
        }
        tie.add(weight);
    }

    /// Let go of ties met fewer than `least` times.
    pub fn fade(&mut self, least: u32) {
        self.ties.retain(|_, tie| tie.count >= least);
        self.tied = vec![Vec::new(); self.words.len()];
        for &(a, b) in self.ties.keys() {
            self.tied[a as usize].push(b);
            self.tied[b as usize].push(a);
        }
    }

    /// Add another web's weights to this one.
    pub fn absorb(&mut self, other: &Web) {
        self.met += other.met;
        let ids: Vec<WordId> = other.words.iter().map(|w| self.intern(w.clone())).collect();
        for (n, weight) in other.weights.iter().enumerate() {
            self.weights[ids[n] as usize].add(weight);
        }
        for (&(a, b), weight) in &other.ties {
            let (a, b) = (ids[a as usize], ids[b as usize]);
            self.tie(a.min(b), a.max(b), weight);
        }
    }

    /// Number the words by the alphabet, so that their order tells nothing of
    /// what was heard.
    pub fn put_in_order(&mut self) {
        let Some(to) = places(&self.words, 0) else {
            return;
        };
        let to_id = |id: WordId| to[id as usize];
        self.words = placed(std::mem::take(&mut self.words), &to);
        self.weights = placed(std::mem::take(&mut self.weights), &to);
        self.ids.values_mut().for_each(|id| *id = to_id(*id));
        let ties = std::mem::take(&mut self.ties).into_iter();
        self.ties = ties
            .map(|((a, b), tie)| {
                let (a, b) = (to_id(a), to_id(b));
                ((a.min(b), a.max(b)), tie)
            })
            .collect();
        self.tied = placed(std::mem::take(&mut self.tied), &to);
        for tied in &mut self.tied {
            tied.iter_mut().for_each(|id| *id = to_id(*id));
            tied.sort_unstable();
        }
    }

    pub fn pack(&self, out: &mut Pack) {
        out.u32(self.met);
        out.u32(self.words.len() as u32);
        for (word, weight) in self.words.iter().zip(&self.weights) {
            out.text(word);
            weight.pack(out);
        }
        out.table(&self.ties, |out, (a, b), tie| {
            out.u32(a);
            out.u32(b);
            tie.pack(out);
        });
    }

    pub fn unpack(from: &mut Unpack<'_>) -> Option<Self> {
        let mut web = Self {
            met: from.u32()?,
            ..Self::default()
        };
        let words = from.u32()?;
        for n in 0..words {
            if web.intern(from.text()?) != n {
                return None;
            }
            web.weights[n as usize] = Weight::unpack(from)?;
        }
        for _ in 0..from.u32()? {
            let (a, b) = (from.u32()?, from.u32()?);
            if a >= b || b >= words {
                return None;
            }
            web.tie(a, b, &Weight::unpack(from)?);
        }
        Some(web)
    }

    fn intern(&mut self, word: String) -> WordId {
        if let Some(&id) = self.ids.get(&word) {
            return id;
        }
        let id = self.words.len() as WordId;
        self.ids.insert(word.clone(), id);
        self.words.push(word);
        self.weights.push(Weight::default());
        self.tied.push(Vec::new());
        id
    }

    pub(crate) fn neighbors(&self, id: WordId) -> &[WordId] {
        &self.tied[id as usize]
    }

    /// Sentences met.
    pub fn met(&self) -> u32 {
        self.met
    }

    /// Ties held.
    pub fn ties(&self) -> usize {
        self.ties.len()
    }

    pub fn id(&self, word: &str) -> Option<WordId> {
        self.ids.get(word).copied()
    }

    pub fn word(&self, id: WordId) -> &str {
        &self.words[id as usize]
    }

    /// Every word, in the order first met.
    pub fn words(&self) -> impl Iterator<Item = (&str, &Weight)> {
        self.words.iter().map(String::as_str).zip(&self.weights)
    }

    #[cfg(feature = "experimental-presence")]
    pub(crate) fn edges(&self) -> impl Iterator<Item = ((WordId, WordId), &Weight)> {
        self.ties.iter().map(|(k, w)| (*k, w))
    }

    pub fn weight(&self, id: WordId) -> Weight {
        self.weights[id as usize]
    }

    pub fn tie_of(&self, a: WordId, b: WordId) -> Weight {
        self.ties
            .get(&(a.min(b), a.max(b)))
            .copied()
            .unwrap_or_default()
    }

    /// Whether a word has been met often enough that what it keeps company
    /// with is a pattern and not an accident.
    pub fn understood(&self, id: WordId) -> bool {
        self.weights[id as usize].count >= TIP_WEIGHT
    }

    /// How much a word tells you: rare words weigh more.
    pub fn information(&self, id: WordId) -> f64 {
        let count = f64::from(self.weights[id as usize].count.max(1));
        (1.0 + f64::from(self.met) / count).ln()
    }

    /// The words most strongly tied to `id`: how often the two met beyond
    /// what chance would give two unrelated words that common, over the
    /// geometric mean of their weights. Words that merely turn up everywhere
    /// score near zero. Strongest first, ties by word.
    pub fn associates(&self, id: WordId, limit: usize) -> Vec<(WordId, f64)> {
        let own = f64::from(self.weights[id as usize].count);
        let mut out: Vec<(WordId, f64)> = self.tied[id as usize]
            .iter()
            .map(|&other| {
                let pair = own * f64::from(self.weights[other as usize].count);
                let by_chance = pair / f64::from(self.met.max(1));
                let shared = f64::from(self.tie_of(id, other).count);
                (other, (shared - by_chance) / pair.max(1.0).sqrt())
            })
            .filter(|&(_, strength)| strength > 0.0)
            .collect();
        out.sort_by(|a, b| {
            b.1.total_cmp(&a.1)
                .then_with(|| self.word(a.0).cmp(self.word(b.0)))
        });
        out.truncate(limit);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_words_are_sorted_for_binary_search() {
        assert!(FUNCTION_WORDS.windows(2).all(|p| p[0] < p[1]));
    }

    #[test]
    fn tokenize_keeps_content_words_only() {
        let words: Vec<String> =
            tokenize("The WOOD statue, in Grandpa's shop -- it's 木工!").collect();
        assert_eq!(
            words,
            ["wood", "statue", "grandpa's", "shop", "it's", "木工"]
        );
    }
    #[cfg(feature = "experimental-long-web")]
    #[test]
    fn sliding_pairs_match_an_independent_distance_oracle() {
        for n in [1, 2, 23, 24, 25, 47, 48, 49, 124, 511] {
            for span in [1, 2, 7, 23, 24, 25, 37, 101] {
                let tokens: Vec<_> = (0..n)
                    .map(|i| format!("term{}", (i * 13 + i / 3) % span))
                    .collect();
                let mut web = Web::default();
                web.learn(&tokens.join(" "), Vadugwi::NEUTRAL);
                let mut expected = std::collections::BTreeSet::new();
                for (i, a) in tokens.iter().enumerate() {
                    for (j, b) in tokens.iter().enumerate().skip(i + 1) {
                        if a != b && j - i < 24 {
                            expected.insert((a.min(b), a.max(b)));
                        }
                    }
                }
                assert_eq!(web.ties(), expected.len());
                assert!(tokens
                    .iter()
                    .all(|w| web.weight(web.id(w).unwrap()).count == 1));
                for (a, b) in expected {
                    assert_eq!(web.tie_of(web.id(a).unwrap(), web.id(b).unwrap()).count, 1);
                }
            }
        }
    }

    #[cfg(feature = "experimental-long-web")]
    #[test]
    fn follow_uses_the_previous_tail_and_next_opening() {
        let words: Vec<_> = (0..100).map(|i| format!("term{i}")).collect();
        let before = words[..50].join(" ");
        let after = words[50..].join(" ");
        let mut web = Web::default();
        web.learn(&before, Vadugwi::NEUTRAL);
        web.learn(&after, Vadugwi::NEUTRAL);
        web.follow(&before, &after, Vadugwi::NEUTRAL);
        for i in 0..50 {
            for j in 50..100 {
                assert_eq!(
                    web.tie_of(web.id(&words[i]).unwrap(), web.id(&words[j]).unwrap())
                        .count,
                    u32::from(i >= 26 && j < 74)
                );
            }
        }
    }
}
