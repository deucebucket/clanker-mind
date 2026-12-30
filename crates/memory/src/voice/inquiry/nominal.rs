//! Offline transfer of a final object position. Every prefix is walked
//! through the question graph. No question strings are retained.
use super::*;
use crate::{Kinds, QuestionRole};

impl Voice {
    fn across(&self, path: &[Token], token: Token) -> bool {
        path[1..path.len() - 1].windows(2).all(|w| {
            let a = if w[0] == TURN { START } else { w[0] };
            self.far
                .get(&(a, w[1]))
                .is_some_and(|f| f.next.contains_key(&token))
        })
    }

    // A supplied noun may fill a productive complement. It cannot
    // discharge an interrogative pronoun by becoming a form of address.
    pub(crate) fn nominal_questions(
        &self,
        kinds: &Kinds,
        moment: &Moment<'_>,
        target: &str,
        role: QuestionRole,
    ) -> Vec<(usize, f64, String)> {
        let inventory = role == QuestionRole::Inventory;
        let definite = role == QuestionRole::Container;
        let value = target.replace(':', " ");
        if target.split(':').any(|s| {
            s.is_empty()
                || !s.chars().all(char::is_alphabetic)
                || closed(s).is_some_and(|part| !(definite && part == Part::Helper))
        }) {
            return vec![];
        }
        let prompt = moment.text.to_lowercase();
        let mut done = Vec::new();
        let mut queue = vec![(vec![START, START], 0.0f64), (vec![TURN, TURN], 0.)];
        while let Some((path, score)) = queue.pop() {
            let n = path.len();
            let (a, b) = (path[n - 2], path[n - 1]);
            let Some(pair) = self.two.get(&(a, b)) else {
                continue;
            };
            if pair.asked == 0 {
                continue;
            }
            let prefix = path[2..]
                .iter()
                .map(|&t| self.words[t as usize].as_str())
                .collect::<Vec<_>>();
            let initial = prefix.first().and_then(|w| closed(w));
            let last = prefix.last().and_then(|w| closed(w));
            let polar = initial == Some(Part::Helper);
            let possession = prefix.iter().any(|w| matches!(*w, "have" | "has"));
            let subject = prefix.iter().any(|w| matches!(*w, "you" | "we"));
            let linked = prefix.iter().any(|w| closed(w) == Some(Part::Link));
            let object = match initial {
                Some(Part::Helper) => {
                    inventory
                        && subject
                        && possession
                        && (last == Some(Part::Marker) || prefix.last() == Some(&"have"))
                }
                Some(Part::Asker) => linked && matches!(last, Some(Part::Link | Part::Marker)),
                _ => false,
            };
            let mut heads = 0;
            let mut mass = 0.;
            for (&id, edge) in &pair.next {
                if id < FIRST_WORD
                    || edge.asked == 0
                    || edge.commas >= edge.asked
                    || path.contains(&id)
                    || !self.across(&path, id)
                {
                    continue;
                }
                let w = &self.words[id as usize];
                let p = f64::from(edge.asked) / f64::from(pair.asked);
                if let Some(part) = closed(w) {
                    // Keep two question types apart. An interrogative
                    // followed by inversion and an extra object can
                    // otherwise splice two incompatible clause frames.
                    let allow = if n == 2 {
                        part == Part::Asker || inventory && part == Part::Helper
                    } else {
                        match part {
                            Part::Listener | Part::Speaker => {
                                polar && !subject && matches!(w.as_str(), "we" | "you")
                            }
                            Part::Helper => polar && subject && !possession && w == "have",
                            Part::Marker => {
                                (linked || possession)
                                    && last != Some(Part::Marker)
                                    && !matches!(
                                        w.as_str(),
                                        "a" | "an"
                                            | "every"
                                            | "each"
                                            | "these"
                                            | "those"
                                            | "this"
                                            | "that"
                                    )
                            }
                            Part::Link => !polar && !linked,
                            _ => false,
                        }
                    };
                    if allow {
                        let mut next = path.clone();
                        next.push(id);
                        queue.push((next, score + p.ln()));
                    }
                    continue;
                }
                if !object || w == target || is_small(w) {
                    continue;
                }
                let evidence = kinds.could_be(w);
                if !matches!(evidence.first(),Some((Part::Thing,count)) if evidence.get(1).is_none_or(|(_,other)|other<count))
                {
                    continue;
                }
                let Some(end) = self.two.get(&(b, id)) else {
                    continue;
                };
                let Some(stop) = end.next.get(&QUESTION).filter(|s| s.asked > 0) else {
                    continue;
                };
                let mut complete = path.clone();
                complete.push(id);
                if !self.across(&complete, QUESTION) {
                    continue;
                }
                mass += p * f64::from(stop.asked) / f64::from(end.asked);
                heads += 1;
            }
            // An established referent needs a determiner. If the graph
            // cannot supply one, do not insert it or emit a bare noun.
            if heads < 2 || (definite && prefix.last() != Some(&"the")) {
                continue;
            }
            // VALUE capitalizes a personal name. This is a common noun
            // supplied by the active role, possibly with a modifier.
            let mut text = self.write(&path[2..], None, moment);
            text.push(' ');
            text.push_str(&value);
            text.push(ENDS[(QUESTION - 1) as usize]);
            if text.contains(',') || prompt.contains(&text.to_lowercase()) {
                continue;
            }
            done.push((polar, heads, score + mass.ln(), text));
        }
        done.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.2.total_cmp(&a.2))
                .then_with(|| a.3.cmp(&b.3))
        });
        let mut seen = BTreeSet::new();
        done.into_iter()
            .filter(|r| seen.insert(r.3.clone()))
            .map(|(_, n, p, q)| (n, p, q))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn probe(lines: &[&str], stock: bool, target: &str, prompt: &str) -> Vec<(usize, f64, String)> {
        run(
            lines,
            if stock {
                QuestionRole::Inventory
            } else {
                QuestionRole::Requirement
            },
            target,
            prompt,
        )
    }
    fn run(
        lines: &[&str],
        stock: QuestionRole,
        target: &str,
        prompt: &str,
    ) -> Vec<(usize, f64, String)> {
        let mut v = Voice::default();
        let mut kinds = Kinds::default();
        for noun in ["bread", "juice", "apples", "pears", "honey", "milk"] {
            kinds.learn(&crate::tagger::tag(&format!("The {noun}."), &kinds));
        }
        for line in lines {
            v.read(line);
        }
        let moment = Moment {
            text: prompt,
            felt: Vadugwi::NEUTRAL,
            earlier: None,
            pull: &HashMap::new(),
            own_name: None,
            names: &Names::new(),
        };
        let result = v.nominal_questions(&kinds, &moment, target, stock);
        assert_eq!(result, v.nominal_questions(&kinds, &moment, target, stock));
        result
    }
    #[test]
    fn an_identified_object_needs_a_supported_determiner() {
        let bare = ["What about juice?", "What about apples?"];
        let marked = ["How about the juice?", "How about the apples?"];
        for target in ["can", "basket", "flask", "box", "bottle"] {
            let role = QuestionRole::Container;
            assert!(run(&bare, role, target, "").is_empty());
            let marked_only = run(&marked, role, target, "");
            assert_eq!(marked_only.len(), 1);
            assert_eq!(marked_only[0].2, format!("How about the {target}?"));
            let mixed = [bare, marked].concat();
            assert_eq!(run(&mixed, role, target, "")[0].2, marked_only[0].2);
        }
        assert!(probe(&marked, true, "can", "").is_empty());
        assert!(probe(&marked, false, "can", "").is_empty());
    }
    #[test]
    fn competing_structures_respond_to_counts() {
        let a = ["Do we have any bread?", "Do we have any milk?"];
        let b = ["Do you have some juice?", "Do you have some apples?"];
        for n in [2, 4, 8, 32] {
            for (frequent, rare, expected) in [
                (a, b, "Do we have any honey?"),
                (b, a, "Do you have some honey?"),
            ] {
                let mut lines = frequent.repeat(n);
                lines.extend(rare);
                assert_eq!(probe(&lines, true, "honey", "")[0].2, expected);
            }
        }
    }
    #[test]
    fn requires_distinct_objects_and_learned_question_endings() {
        for rows in [
            vec![],
            vec!["What about bread?"; 32],
            vec!["What about bread?", "What about juice."],
            vec!["What about bread?", "What about juice now?"],
            vec!["What about bread?", "What about honey?"],
            vec!["What is it, bread?", "What is it, juice?"],
            vec!["What do you have any bread?", "What do you have any juice?"],
            vec!["What about, bread?", "What about, juice?"],
        ] {
            assert!(probe(&rows, true, "honey", "").is_empty(), "{rows:?}");
        }
    }
    #[test]
    fn transfer_uses_target_role_and_preserves_modifiers() {
        let lines = [
            "What about bread?",
            "What about juice?",
            "Do you have any pears?",
            "Do you have any apples?",
        ];
        for target in ["honey", "glass:jars", "blank:cards", "cotton:thread"] {
            let direct = probe(&lines, true, target, "");
            assert!(direct.len() >= 2, "{direct:?}");
            assert_eq!(direct[0].0, 2);
            assert_eq!(
                direct[0].2,
                format!("Do you have any {}?", target.replace(':', " "))
            );
            let other = probe(&lines, false, target, "");
            assert_eq!(other.len(), 1);
            assert_eq!(
                other[0].2,
                format!("What about {}?", target.replace(':', " "))
            );
            assert!(probe(&lines, false, target, &other[0].2).is_empty());
        }
        for word in [
            "",
            "the",
            "her",
            "you",
            "i",
            "my:bread",
            "corn?",
            "a:b",
            "milk::jug",
        ] {
            assert!(probe(&lines, true, word, "").is_empty());
        }
    }
}
