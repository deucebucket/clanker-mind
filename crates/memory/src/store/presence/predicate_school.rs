//! Separate evidence for word roles. No speaker, sentence, or generative edge.
//! Each independent reviewed source casts at most one vote per context.
use super::{frames, AffectFrame};
use crate::{
    codec::{Pack, Unpack},
    voice::Voice,
};
use std::collections::BTreeMap;

const MAGIC: &[u8] = b"CLROLE01";
type Evidence = BTreeMap<String, u32>;

/// Off-line reviewed books only. Source IDs must identify independent origins.
#[derive(Default)]
pub struct PredicateSchool {
    // A withdrawn source retains its revision, with no words.
    records: BTreeMap<u64, (u64, Evidence)>,
}

impl PredicateSchool {
    /// Replace a reviewed source. Return None for invalid or conflicting revisions.
    pub fn review(&mut self, source: u64, revision: u64, sentences: &[String]) -> Option<bool> {
        if sentences.is_empty() {
            return None;
        }
        let mut voice = Voice::default();
        for text in sentences {
            if crate::boundary(text) != crate::Boundary::Closed
                || !text.trim().ends_with(['.', '!'])
                || crate::passages(text).as_slice() != std::slice::from_ref(text)
            {
                return None;
            }
            voice.read(text);
        }
        let mut evidence = Evidence::new();
        for word in voice.words() {
            if word.is_empty() || !word.chars().all(char::is_alphabetic) {
                continue;
            }
            let (positive, negative) = voice.predicate_counts(word);
            let mut bits = 0;
            for (i, n) in positive.into_iter().chain(negative).enumerate() {
                if n > 0 {
                    bits |= 1 << i;
                }
            }
            if bits != 0 {
                evidence.insert(word.clone(), bits);
            }
        }
        if evidence.is_empty() {
            return None;
        }
        self.replace(source, revision, evidence)
    }
    /// Remove all votes for one source without permitting stale replay.
    pub fn withdraw(&mut self, source: u64, revision: u64) -> Option<bool> {
        self.replace(source, revision, Evidence::new())
    }
    fn replace(&mut self, source: u64, revision: u64, evidence: Evidence) -> Option<bool> {
        if revision == 0 {
            return None;
        }
        if let Some((old, prior)) = self.records.get(&source) {
            if revision < *old {
                return Some(false);
            }
            if revision == *old {
                return (*prior == evidence).then_some(false);
            }
        }
        self.records.insert(source, (revision, evidence));
        Some(true)
    }
    /// Count contexts corroborated by at least two sources. Conflicting
    /// uses count immediately, even before another source confirms them.
    pub fn evidence(&self, word: &str) -> (u32, u32) {
        let (mut once, mut twice) = (0u32, 0u32);
        for (_, book) in self.records.values() {
            if let Some(&bits) = book.get(word) {
                twice |= once & bits;
                once |= bits;
            }
        }
        (
            (twice & ((1 << 15) - 1)).count_ones(),
            (once >> 15).count_ones(),
        )
    }
    /// A grammatical hypothesis only. This does not classify emotion.
    pub fn shadow(&self, text: &str) -> Option<Vec<AffectFrame>> {
        frames::parse(text, |word| {
            let (yes, no) = self.evidence(word);
            yes >= 2 && yes > no
        })
    }
    /// Canonical per-source masks, independent of sentence order.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Pack(MAGIC.to_vec());
        for (&id, (rev, book)) in &self.records {
            out.0.extend(id.to_le_bytes());
            out.0.extend(rev.to_le_bytes());
            out.u32(book.len().try_into().expect("too many words"));
            for (word, bits) in book {
                out.text(word);
                out.u32(*bits);
            }
        }
        let checksum = crate::store::fnv1a64(&out.0);
        out.0.extend(checksum.to_le_bytes());
        out.0
    }
    /// Reject incomplete, corrupt or noncanonical snapshots.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let (body, check) = bytes.split_at_checked(bytes.len().checked_sub(8)?)?;
        if crate::store::fnv1a64(body).to_le_bytes() != check {
            return None;
        }
        let mut data = Unpack(body.strip_prefix(MAGIC)?);
        let number = |d: &mut Unpack<'_>| Some(u64::from(d.u32()?) | (u64::from(d.u32()?) << 32));
        let mut school = Self::default();
        while !data.0.is_empty() {
            let id = number(&mut data)?;
            let rev = number(&mut data)?;
            let mut book = Evidence::new();
            for _ in 0..data.u32()? {
                let w = data.text()?;
                let bits = data.u32()?;
                if w.is_empty()
                    || !w.chars().all(char::is_alphabetic)
                    || w.to_lowercase() != w
                    || bits == 0
                    || bits >> 25 != 0
                {
                    return None;
                }
                book.insert(w, bits);
            }
            school.replace(id, rev, book)?;
        }
        (school.encode() == bytes).then_some(school)
    }
}
