//! Shadow search. Every transition, including the ending, must have
//! question evidence. No additional question words are supplied here.
use super::*;
use crate::tagger::{closed, Part};

const QUESTION: Token = 2;
mod nominal;

impl Voice {
    // Audit an externally supplied probe without adding transitions.
    // Each row gives opening/continuation evidence in both start contexts,
    // then the number of earlier pairs missing longer-range support.
    pub(crate) fn question_links(&self, words: &[&str]) -> Vec<[u32; 3]> {
        let mut path = vec![Some(START), Some(START)];
        let mut rows = Vec::new();
        for token in words
            .iter()
            .map(|w| self.ids.get(*w).copied())
            .chain([Some(QUESTION)])
        {
            let at = path.len() - 2;
            let count = |turn| {
                let id = |i: usize| if turn && i < 2 { Some(TURN) } else { path[i] };
                let pair = self.two.get(&(id(at)?, id(at + 1)?))?;
                Some(pair.next.get(&token?)?.asked)
            };
            let missing = path[1..path.len() - 1]
                .windows(2)
                .filter(|w| {
                    let [Some(a), Some(b)] = **w else {
                        return true;
                    };
                    !self
                        .far
                        .get(&(a, b))
                        .is_some_and(|f| token.is_some_and(|t| f.next.contains_key(&t)))
                })
                .count();
            rows.push([
                count(false).unwrap_or(0),
                count(true).unwrap_or(0),
                missing as u32,
            ]);
            path.push(token);
        }
        rows
    }

    pub(crate) fn questions(
        &self,
        moment: &Moment<'_>,
        anchors: [&str; 2],
        coherent: bool,
    ) -> Vec<(f64, String)> {
        self.question_search(moment, anchors, coherent, false, None)
    }

    pub(crate) fn question_search(
        &self,
        moment: &Moment<'_>,
        anchors: [&str; 2],
        coherent: bool,
        preserve_frame: bool,
        focus: Option<(&str, bool)>,
    ) -> Vec<(f64, String)> {
        // Compare routes that share a final pair but ask a different
        // question or use a different auxiliary. Only in the offline trial.
        let frame = |path: &[Token]| {
            if !preserve_frame || !coherent {
                return (None, None);
            }
            (
                path.get(2).copied(),
                path[2..]
                    .iter()
                    .copied()
                    .find(|&t| closed(&self.words[t as usize]) == Some(Part::Helper)),
            )
        };
        let ids = anchors.map(|s| self.ids.get(s).copied());
        if ids == [None, None] {
            return vec![];
        }
        // The pair and evidence flags determine local probabilities. Keep
        // only improving arrivals to bound cycles. In whole-context mode
        // this pruning is approximate: older pairs may rule out different
        // future words. No path is cut and returned as a finished question.
        let prompt = self.tokens(moment, moment.text);
        let mut best = BTreeMap::new();
        let mut paths = vec![(0.0f64, vec![START, START], 0u8), (0., vec![TURN, TURN], 0)];
        let mut finished = Vec::new();
        while !paths.is_empty() {
            let mut grown = Vec::new();
            for (score, path, flags) in paths {
                let a = path[path.len() - 2];
                let b = path[path.len() - 1];
                if best
                    .get(&(a, b, flags, frame(&path)))
                    .is_some_and(|&prior| prior > score)
                {
                    continue;
                }
                let Some(pair) = self.two.get(&(a, b)) else {
                    continue;
                };
                if pair.asked == 0 {
                    continue;
                }
                for (&token, step) in &pair.next {
                    if step.asked == 0 {
                        continue;
                    }
                    if let Some((requested, past)) = focus {
                        // Only constrain roles. The graph supplies all words,
                        // their order and the stop. A missing path stays missing.
                        if token == QUESTION {
                            if flags & 24 != 24 {
                                continue;
                            }
                        } else if token >= FIRST_WORD {
                            let word = self.words[token as usize].as_str();
                            match closed(word) {
                                Some(Part::Asker) if word != requested => continue,
                                Some(Part::Speaker | Part::Other | Part::Not) => continue,
                                Some(Part::Helper) => {
                                    let tense = match word {
                                        "did" | "was" | "were" => true,
                                        "do" | "does" | "am" | "are" | "is" => false,
                                        _ => continue,
                                    };
                                    if tense != past || flags & 16 != 0 {
                                        continue;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    if coherent {
                        // Require a single opening question role. Later
                        // tokens must have been seen beyond every earlier
                        // pair in some sentence, including the ending mark.
                        let asks = token >= FIRST_WORD
                            && closed(&self.words[token as usize]) == Some(Part::Asker);
                        if (path.len() == 2) != asks || path[2..].contains(&token) {
                            continue;
                        }
                        if path[1..path.len() - 1].windows(2).any(|w| {
                            let a = if w[0] == TURN { START } else { w[0] };
                            !self
                                .far
                                .get(&(a, w[1]))
                                .is_some_and(|f| f.next.contains_key(&token))
                        }) {
                            continue;
                        }
                    }
                    let logp = score + (f64::from(step.asked) / f64::from(pair.asked)).ln();
                    if token == QUESTION {
                        if flags & 3 != 0 && flags & 4 != 0 {
                            let mut words = path[2..].to_vec();
                            words.push(QUESTION);
                            let text = self.write(&words, None, moment);
                            if self.tokens(moment, &text) != prompt {
                                finished.push(((flags & 3).count_ones(), logp, text));
                            }
                        }
                        continue;
                    }
                    if token < FIRST_WORD {
                        continue;
                    }
                    let word = &self.words[token as usize];
                    let mut mask = flags;
                    if ids[0] == Some(token) {
                        mask |= 1;
                    } else if ids[1] == Some(token) {
                        mask |= 2;
                    } else if closed(word) == Some(Part::Asker) {
                        mask |= 4;
                    } else if !is_small(word) {
                        continue;
                    }
                    if focus.is_some() {
                        match closed(word) {
                            Some(Part::Listener) => mask |= 8,
                            Some(Part::Helper) => mask |= 16,
                            _ => {}
                        }
                    }
                    let mut next = path.clone();
                    next.push(token);
                    let key = (b, token, mask, frame(&next));
                    if best.get(&key).is_some_and(|&prior| prior >= logp) {
                        continue;
                    }
                    best.insert(key, logp);
                    grown.push((logp, next, mask));
                }
            }
            paths = grown;
        }
        finished.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.total_cmp(&a.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        let mut seen = BTreeSet::new();
        finished
            .into_iter()
            .filter(|(_, _, s)| seen.insert(s.clone()))
            .map(|(_, v, s)| (v, s))
            .collect()
    }
}

impl Voice {
    pub(crate) fn report_fit(&self, moment: &Moment<'_>, text: &str) -> Option<f64> {
        let (given, alone, words) = self.weigh(moment, text);
        (words > 0).then(|| self.worth(given, alone, words))
    }

    // Necessary final statement edges for the independent report audit.
    // An edge alone says nothing about the reachability of its prefix.
    pub(crate) fn report_edges(&self, word: &str) -> [u32; 5] {
        let Some(&id) = self.ids.get(word) else {
            return [0; 5];
        };
        let count = |a, b| {
            self.one
                .get(&a)
                .and_then(|f| f.next.get(&b))
                .map_or(0, |step| step.count - step.asked)
        };
        let mut result = [0; 5];
        result[0] = count(id, 1);
        for (slot, carrier) in result[1..]
            .iter_mut()
            .zip(["were", "felt", "not", "weren't"])
        {
            if let Some(&t) = self.ids.get(carrier) {
                *slot = count(t, id);
            }
        }
        result
    }

    /// Inspect whether statement transitions can express a report. The
    /// coverage flags are necessary conditions, not a parse or an answer.
    pub(crate) fn report_paths(
        &self,
        moment: &Moment<'_>,
        report: &crate::StateReport,
    ) -> Vec<(f64, String)> {
        self.walk_reports(moment, report, false)
    }

    pub(crate) fn walk_reports(
        &self,
        moment: &Moment<'_>,
        report: &crate::StateReport,
        backoff: bool,
    ) -> Vec<(f64, String)> {
        self.search_reports(moment, report, backoff, None)
    }

    // Shadow only. Person agreement is grammatical. Evidence that the
    // inflections can share complements comes from actual sentence ends.
    // The inferred edge never becomes a count, a claim or a spoken draft.
    pub(crate) fn person_paths(
        &self,
        moment: &Moment<'_>,
        report: &crate::StateReport,
    ) -> Vec<(f64, String)> {
        let (donors, to): (&[&str], _) = if report.negated {
            (&["wasn't", "isn't", "aren't"], "weren't")
        } else {
            (&["was", "am", "i'm", "are", "is"], "were")
        };
        let inferred = donors
            .iter()
            .filter_map(|from| self.person_prior(from, to, &report.predicate))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        self.search_reports(moment, report, true, inferred)
    }

    // A complement after a copula can also be a destination. Compare
    // distinct statement contexts, excluding questions and unfinished runs.
    pub(crate) fn place_reading(&self, word: &str) -> bool {
        let Some(&head) = self.ids.get(word) else {
            return false;
        };
        let evidence = |terms: &[&str]| {
            terms
                .iter()
                .filter_map(|w| self.ids.get(*w))
                .filter_map(|&first| self.two.get(&(first, head)))
                .filter_map(|f| f.next.get(&1))
                .map(|s| u64::from(s.count - s.asked))
                .filter(|n| *n > 0)
                .fold((0, 0u64), |(distinct, sum), n| (distinct + 1, sum + n))
        };
        let (distinct, motion) = evidence(&[
            "went", "came", "arrived", "returned", "stayed", "back", "at",
        ]);
        let (_, feeling) = evidence(&["feel", "felt", "feeling", "very", "seem", "seemed"]);
        distinct >= 2 && motion > feeling
    }

    fn person_prior(&self, from: &str, to: &str, predicate: &str) -> Option<(Token, f64)> {
        let (&source, &target, &head) = (
            self.ids.get(from)?,
            self.ids.get(to)?,
            self.ids.get(predicate)?,
        );
        let observed = self.one.get(&target)?;
        if observed.next.get(&head).is_some_and(|s| s.count > s.asked) {
            return None;
        }
        let ends = |a, b| {
            self.two
                .get(&(a, b))
                .and_then(|f| f.next.get(&1))
                .map_or(0, |s| s.count - s.asked)
        };
        let hits = ends(source, head);
        if hits == 0 {
            return None;
        }
        let donors = self.one.get(&source)?;
        let mut shared = 0;
        let mut mass = 0u64;
        let mut total = 0u64;
        for &word in donors.next.keys().filter(|&&w| w >= FIRST_WORD) {
            let n = ends(source, word);
            total += u64::from(n);
            if n == 0 || word == head {
                continue;
            }
            let common = n.min(ends(target, word));
            shared += usize::from(common > 0);
            mass += u64::from(common);
        }
        if shared < 2 {
            return None;
        }
        let support = mass as f64 / total as f64;
        Some((
            target,
            support * f64::from(hits) / f64::from(donors.total - donors.asked),
        ))
    }

    fn search_reports(
        &self,
        moment: &Moment<'_>,
        report: &crate::StateReport,
        backoff: bool,
        inferred: Option<(Token, f64)>,
    ) -> Vec<(f64, String)> {
        let Some(&head) = self.ids.get(&report.predicate) else {
            return Vec::new();
        };
        let mut best = BTreeMap::new();
        let mut paths = vec![
            (0f64, vec![START, START], false, false, false),
            (0f64, vec![TURN, TURN], false, false, false),
        ];
        let mut done = Vec::new();
        while !paths.is_empty() {
            let mut grown = Vec::new();
            for (weight, path, listener, speech, denied) in paths {
                let a = path[path.len() - 2];
                let b = path[path.len() - 1];
                // Counterfactual: allow sparse terminal transitions to borrow
                // statement evidence from the previous word. Only the
                // separate person trial can infer the last lexical edge.
                if backoff && listener && speech && denied == report.negated && b != head {
                    let step = |x, y, z| {
                        let one = self.one.get(&y)?;
                        let count = one.next.get(&z).map_or(0, |edge| edge.count - edge.asked);
                        let prior = if count > 0 {
                            f64::from(count) / f64::from(one.total - one.asked)
                        } else {
                            let (carrier, prior) = inferred?;
                            if y != carrier || z != head {
                                return None;
                            }
                            prior
                        };
                        let pair = self.two.get(&(x, y));
                        let n = pair
                            .and_then(|f| f.next.get(&z))
                            .map_or(0, |e| e.count - e.asked);
                        let total = pair.map_or(0, |f| f.total - f.asked);
                        Some(
                            ((f64::from(n) + JOIN_DOUBT * prior) / (f64::from(total) + JOIN_DOUBT))
                                .ln(),
                        )
                    };
                    if let (Some(join), Some(end)) = (step(a, b, head), step(b, head, 1)) {
                        let mut words = path[2..].to_vec();
                        words.extend([head, 1]);
                        let text = self.write(&words, None, moment);
                        if report.supports_draft(&text) {
                            done.push((weight + join + end, text));
                        }
                    }
                }
                let Some(pair) = self.two.get(&(a, b)) else {
                    continue;
                };
                let total = pair.total - pair.asked;
                for (&t, count) in &pair.next {
                    let seen = count.count - count.asked;
                    if seen == 0 {
                        continue;
                    }
                    let next = weight + (f64::from(seen) / f64::from(total)).ln();
                    if !backoff
                        && t == 1
                        && b == head
                        && listener
                        && speech
                        && denied == report.negated
                    {
                        let mut words = path[2..].to_vec();
                        words.push(t);
                        done.push((next, self.write(&words, None, moment)));
                    }
                    if t < FIRST_WORD || b == head || (backoff && t == head) {
                        continue;
                    }
                    let word = &self.words[t as usize];
                    let reporting = matches!(
                        word.as_str(),
                        "said"
                            | "mentioned"
                            | "reported"
                            | "told"
                            | "wrote"
                            | "explained"
                            | "described"
                    );
                    let neg = matches!(
                        word.as_str(),
                        "not" | "wasn't" | "weren't" | "didn't" | "isn't" | "aren't"
                    );
                    if neg && (denied || !report.negated || !speech) {
                        continue;
                    }
                    if reporting && (speech || !listener) {
                        continue;
                    }
                    if t != head
                        && !reporting
                        && !neg
                        && !is_small(word)
                        && !matches!(word.as_str(), "felt" | "feel" | "feeling")
                    {
                        continue;
                    }
                    let listener = listener || closed(word) == Some(Part::Listener);
                    let speech = speech || reporting;
                    let denied = denied || neg;
                    let key = (b, t, listener, speech, denied);
                    if best.get(&key).is_some_and(|&prior| prior >= next) {
                        continue;
                    }
                    best.insert(key, next);
                    let mut words = path.clone();
                    words.push(t);
                    grown.push((next, words, listener, speech, denied));
                }
            }
            paths = grown;
        }
        done.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let mut seen = BTreeSet::new();
        done.retain(|(_, text)| seen.insert(text.clone()));
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(voice: &Voice, prompt: &str, object: &str, strict: bool) -> Vec<(f64, String)> {
        let moment = Moment {
            text: prompt,
            felt: Vadugwi::NEUTRAL,
            earlier: None,
            pull: &HashMap::new(),
            own_name: None,
            names: &Names::new(),
        };
        voice.questions(&moment, ["opened", object], strict)
    }

    #[test]
    fn question_evidence_is_required_and_echoes_are_excluded() {
        for object in ["gate", "door", "box", "window", "cabinet", "parcel"] {
            let prompt = format!("Who opened the {object}?");
            let mut v = Voice::default();
            v.read(&format!("Dara opened the {object}."));
            for strict in [false, true] {
                assert!(paths(&v, &prompt, object, strict).is_empty());
            }
            let q = format!("What about the {object}?");
            v.read(&q);
            for strict in [false, true] {
                let found = paths(&v, &prompt, object, strict);
                assert_eq!(found.len(), 1);
                assert_eq!(found[0].1, q);
                assert!(paths(&v, &q, object, strict).is_empty());
                assert!(paths(&v, &prompt, "unknown", strict).is_empty());
                assert_eq!(paths(&v, &prompt, object, strict), found);
            }
        }
    }

    #[test]
    fn cross_sentence_splice_lacks_long_range_evidence() {
        let mut v = Voice::default();
        v.read("What about the dog?");
        v.read("Are you asking about the door?");
        let q = "Who opened the door?";
        assert!(paths(&v, q, "door", false)
            .iter()
            .any(|(_, s)| s == "What about the door?"));
        assert!(paths(&v, q, "door", true).is_empty());
    }

    #[test]
    fn agreement_needs_shared_statement_endings_and_preserves_observed_counts() {
        for predicate in [
            "sad",
            "grateful",
            "calm",
            "confident",
            "relieved",
            "excited",
        ] {
            for negated in [true, false] {
                let mut v = Voice::default();
                let report = crate::StateReport {
                    turn: 1,
                    predicate: predicate.into(),
                    negated,
                    felt: Vadugwi::NEUTRAL,
                };
                let moment = Moment {
                    text: "",
                    felt: report.felt,
                    earlier: None,
                    pull: &HashMap::new(),
                    own_name: None,
                    names: &Names::new(),
                };
                let (from, to, opposite) = if negated {
                    ("wasn't", "weren't", "was")
                } else {
                    ("was", "were", "wasn't")
                };
                v.read(&format!("You said you {to} patient."));
                v.read(&format!("Jo {from} patient."));
                v.read(&format!("Jo {from} {predicate}."));
                assert!(v.person_paths(&moment, &report).is_empty());
                v.read(&format!("They {to} ready."));
                v.read(&format!("Jo {from} ready?"));
                assert!(v.person_paths(&moment, &report).is_empty());
                v.read(&format!("Jo {from} ready."));
                let before = v.report_edges(predicate);
                let got = v.person_paths(&moment, &report);
                assert_eq!(got.len(), 1, "{predicate} {negated}");
                assert_eq!(got[0].1, format!("You said you {to} {predicate}."));
                assert!(got[0].0.is_finite() && got[0].0 < 0.);
                assert_eq!(got, v.person_paths(&moment, &report));
                assert_eq!(v.report_edges(predicate), before);
                assert!(v.walk_reports(&moment, &report, true).is_empty());
                for other in ["confused", "upset", "worried"] {
                    v.read(&format!("Jo {opposite} {other}."));
                    v.read(&format!("Jo {from} {other}?"));
                    v.read(&format!("Jo {from} {other} yesterday."));
                    v.read(&format!("Lee seemed {other}."));
                    assert!(v.person_prior(from, to, other).is_none());
                }
                v.read(&format!("They {to} {predicate}."));
                assert!(v.person_prior(from, to, predicate).is_none());
                assert_eq!(
                    v.person_paths(&moment, &report),
                    v.walk_reports(&moment, &report, true)
                );
            }
        }
    }

    #[test]
    fn terminal_backoff_requires_both_statement_edges_and_keeps_scope() {
        for predicate in ["happy", "calm", "joyful", "sad", "confident", "relaxed"] {
            for negated in [true, false] {
                let report = crate::StateReport {
                    turn: 2,
                    predicate: predicate.into(),
                    negated,
                    felt: Vadugwi::NEUTRAL,
                };
                let names = Names::new();
                let moment = Moment {
                    text: "",
                    felt: Vadugwi::NEUTRAL,
                    earlier: None,
                    pull: &HashMap::new(),
                    own_name: None,
                    names: &names,
                };
                let mut v = Voice::default();
                let carrier = if negated { "were not" } else { "were" };
                v.read(&format!("You said you {carrier} outside."));
                v.read(&format!("You said they {carrier} outside."));
                let edge = if negated { "are not" } else { "were" };
                v.read(&format!("They {carrier} {predicate}?"));
                assert!(v.walk_reports(&moment, &report, true).is_empty());
                v.read(&format!("They {edge} {predicate} today."));
                assert!(v.walk_reports(&moment, &report, true).is_empty());
                v.read(&format!("Everyone seemed {predicate}."));
                assert!(v.report_paths(&moment, &report).is_empty());
                let checked = v.walk_reports(&moment, &report, true);
                assert_eq!(checked.len(), 1);
                assert_eq!(checked[0].1, format!("You said you {carrier} {predicate}."));
            }
        }
    }

    #[test]
    fn evidence_search_requires_question_free_edges_and_explicit_negation() {
        for word in ["sleepy", "hopeful", "happy", "sad", "tired", "excited"] {
            let mut v = Voice::default();
            let mut report = crate::StateReport {
                turn: 1,
                predicate: word.into(),
                negated: false,
                felt: Vadugwi::NEUTRAL,
            };
            let names = Names::new();
            let moment = Moment {
                text: "",
                felt: Vadugwi::NEUTRAL,
                earlier: None,
                pull: &HashMap::new(),
                own_name: None,
                names: &names,
            };
            v.read(&format!("You said you were {word}?"));
            assert!(v.report_paths(&moment, &report).is_empty());
            v.read("You said you were outside.");
            v.read(&format!("They thought you were {word}."));
            let rows = v.report_paths(&moment, &report);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].1, format!("You said you were {word}."));
            report.negated = true;
            assert!(v.report_paths(&moment, &report).is_empty());
            v.read(&format!("They thought you were not {word}."));
            let denied = v.report_paths(&moment, &report);
            assert_eq!(denied.len(), 1);
            assert_eq!(denied[0].1, format!("You said you were not {word}."));
            report.negated = false;
            assert_eq!(v.report_paths(&moment, &report)[0].1, rows[0].1);
        }
    }
}
