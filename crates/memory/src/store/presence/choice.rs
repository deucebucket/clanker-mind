//! Read-only role experiment. Offering two alternatives is neither a fact
//! about the visitor nor evidence of a preference belonging to the mind.
use super::states::scope;
mod framing;
mod requirements;

#[derive(Clone, Default)]
pub(super) struct Choices {
    turn: u64,
    frame: framing::Frame,
    decision: Option<requirements::Decision>,
    active: Option<(String, String, u64)>,
    asked: bool,
    carry: bool,
    interrupted: bool,
}

fn action(word: &str) -> bool {
    matches!(word, "pick" | "prefer" | "choose" | "select" | "take")
}

fn label(word: &str) -> bool {
    word.chars().all(char::is_alphabetic)
        && !matches!(
            word,
            "i" | "it"
                | "you"
                | "he"
                | "she"
                | "a"
                | "the"
                | "an"
                | "this"
                | "that"
                | "another"
                | "which"
                | "what"
                | "one"
                | "both"
                | "neither"
                | "not"
                | "no"
                | "yes"
                | "or"
                | "and"
                | "to"
                | "do"
                | "would"
        )
}

fn disallowed(words: &[&str]) -> bool {
    words.iter().any(|w| {
        w.ends_with("n't")
            || matches!(
                *w,
                "not"
                    | "neither"
                    | "never"
                    | "said"
                    | "asked"
                    | "wrote"
                    | "told"
                    | "quoted"
                    | "wondered"
                    | "whether"
                    | "suppose"
                    | "pretend"
                    | "imagine"
            )
    })
}

// Require an addressee and governing action, or a direct imperative.
// A comparative about an object need not be a request for a preference.
fn request(words: &[&str], question: bool) -> bool {
    let w = words.strip_prefix(&["please"]).unwrap_or(words);
    if disallowed(w) {
        return false;
    }
    if let Some(first) = w.first() {
        if matches!(*first, "pick" | "choose" | "select") {
            return true;
        }
    }
    if !question {
        return false;
    }
    w.windows(3).any(|s| {
        matches!(s[0], "would" | "do" | "will" | "could" | "can")
            && s[1] == "you"
            && (action(s[2]) || matches!(s[2], "like" | "want"))
    }) || w
        .windows(4)
        .any(|s| matches!(s[0], "would" | "do") && s[1] == "you" && s[2] == "rather" && label(s[3]))
}

fn alternatives<'a>(words: &[&'a str]) -> Option<(&'a str, &'a str)> {
    let separators = words.iter().filter(|w| matches!(**w, "or" | "and")).count();
    if separators != 1 || disallowed(words) {
        return None;
    }
    // Articles identify the edge of a noun phrase. Accept one content
    // word, or contrasting modifiers of the very same explicit head.
    let article = |w: &str| matches!(w, "the" | "a" | "an");
    let (left, right) = match words {
        [.., d, a, head, "or", e, b, other]
            if article(d) && article(e) && head == other && label(head) =>
        {
            (*a, *b)
        }
        [.., d, a, "or", e, b] if article(d) && article(e) => (*a, *b),
        [.., "between", d, a, "and", e, b] if article(d) && article(e) => (*a, *b),
        [.., "between", a, "and", b] => (*a, *b),
        [a, "or", b] => (*a, *b),
        [.., verb, a, "or", b]
            if action(verb)
                || matches!(
                    *verb,
                    "either" | "rather" | "like" | "want" | "have" | "considering" | "are"
                ) =>
        {
            (*a, *b)
        }
        _ => return None,
    };
    (left != right && label(left) && label(right)).then_some((left, right))
}

impl Choices {
    pub(super) fn observe(&mut self, text: &str) {
        self.turn += 1;
        self.frame.observe(text, self.turn);
        if let Some(d) = &mut self.decision {
            d.advance(text, self.turn);
        }
        self.asked = false;
        let Some((visible, _)) = scope::scan(text) else {
            self.active = None;
            return;
        };
        let raw = visible.to_lowercase();
        for sentence in raw.split_inclusive(['.', '!', '?', ';']) {
            let sentence = sentence.trim();
            if sentence.is_empty() {
                continue;
            }
            let question = sentence.ends_with('?');
            let body = sentence.trim_end_matches(['.', '!', '?', ';']);
            let words: Vec<_> = body
                .split_whitespace()
                .map(|t| t.trim_matches([',', ':']))
                .collect();
            if sentence.contains(scope::OBJECT) || disallowed(&words) {
                self.active = None;
                self.asked = false;
                continue;
            }
            // A name preceding a comma may direct the choice to someone
            // else. Unknown recipients cannot borrow this chat's choice.
            let other = body.split_once(',').is_some_and(|(head, _)| {
                label(head)
                    && !matches!(
                        head,
                        "clanker" | "please" | "thanks" | "well" | "so" | "okay"
                    )
            }) || words
                .windows(2)
                .any(|p| p[0] == "for" && !matches!(p[1], "you" | "your" | "yourself"));
            if other
                && (question
                    || request(&words, question)
                    || words.contains(&"or")
                    || words.contains(&"between"))
            {
                self.active = None;
                self.asked = false;
                continue;
            }
            let ask = request(&words, question);
            let mut pair = None;
            let mut ambiguous = false;
            for clause in body.split([',', ':', '—']) {
                let terms: Vec<_> = clause.split_whitespace().collect();
                if let Some(found) = alternatives(&terms) {
                    ambiguous |= pair.is_some();
                    pair = Some(found);
                }
            }
            if !sentence.ends_with(['.', '?', '!', ';']) && (pair.is_some() || ask) {
                self.asked = false;
                self.active = None;
                continue;
            }
            let contrast = words.iter().any(|w| matches!(*w, "or" | "between"));
            let reset = words.iter().any(|w| {
                matches!(
                    *w,
                    "chose"
                        | "decided"
                        | "picked"
                        | "instead"
                        | "forget"
                        | "changed"
                        | "cancel"
                        | "ignore"
                        | "unrelated"
                        | "anyway"
                )
            }) || words.windows(2).any(|p| {
                matches!(
                    p,
                    ["new" | "different", "topic" | "question" | "subject"]
                        | ["i", "choose" | "prefer" | "pick"]
                )
            });
            if ambiguous || reset || (contrast && pair.is_none()) {
                self.active = None;
                self.asked = false;
                continue;
            }
            if let Some((a, b)) = pair {
                self.interrupted = false;
                self.active = Some((a.into(), b.into(), self.turn));
            }
            if ask {
                let explicit = words.windows(2).any(|p| {
                    matches!(
                        p,
                        ["the" | "those", "two" | "options" | "choices"] | ["of", "those" | "them"]
                    )
                });
                let pronoun = words.windows(2).any(|p| {
                    matches!(
                        p,
                        ["which", "one" | "would" | "do" | "will" | "could"]
                            | ["pick" | "choose" | "prefer" | "select", "one" | "either"]
                    )
                });
                let points_back = explicit || (pronoun && !self.interrupted);
                self.asked = self.active.is_some() && (pair.is_some() || points_back);
                if !self.asked {
                    self.active = None;
                }
            } else if question && pair.is_none() {
                self.active = None;
                self.asked = false;
            } else if pair.is_some() {
                self.asked = false;
            } else if let Some((a, b, _)) = &self.active {
                // Keep the pair available for an explicit reference, but a
                // bare pronoun after a new subject has no reliable referent.
                let related = words.iter().any(|w| *w == a || *w == b);
                let incidental = matches!(
                    words.first(),
                    Some(&"thanks" | &"thank" | &"please" | &"it's" | &"it")
                );
                if !related && !incidental {
                    self.interrupted = true;
                    self.asked = false;
                }
            }
        }
    }
}

impl super::Local {
    /// The trial is available only on a deliberately frozen presence.
    pub fn track_choices(&mut self) {
        if self.frozen {
            self.choices.get_or_insert_with(Choices::default);
        }
    }
    /// Enable a speaker-local comparison only in the frozen trial.
    pub fn track_requirements(&mut self) {
        self.track_choices();
        if let Some(c) = &mut self.choices {
            c.decision.get_or_insert_with(Default::default);
        }
    }
    /// Unresolved option, resource (empty for an unknown requirement)
    /// and source turn, only for the current request.
    pub fn choice_gaps(&self) -> Vec<(&str, &str, u64)> {
        self.choices
            .as_ref()
            .and_then(|s| s.decision.as_ref())
            .map(|d| d.gaps())
            .unwrap_or_default()
    }
    /// Unresolved nominal target and the type of evidence required.
    pub fn question_targets(&self) -> Vec<(&str, crate::QuestionRole)> {
        self.choices
            .as_ref()
            .and_then(|s| s.decision.as_ref())
            .map(|d| d.question_targets())
            .unwrap_or_default()
    }
    /// Offer turn followed by requirement and availability turns for each
    /// resource in key order, left option first.
    pub fn choice_proof(&self) -> Option<(&str, u64, Vec<u64>)> {
        self.choices.as_ref()?.decision.as_ref()?.proof()
    }
    /// In the frozen comparison, give referenced options the same pull
    /// as if the speaker had just named them. No target gets preference.
    pub fn carry_choices(&mut self) {
        self.track_choices();
        if let Some(state) = &mut self.choices {
            state.carry = true;
        }
    }

    pub(in crate::store) fn prior_options(&self, text: &str) -> Option<(String, String)> {
        let mut preview = self.choices.as_ref().filter(|c| c.carry)?.clone();
        preview.observe(text);
        if let Some(d) = &preview.decision {
            let (a, b, source) = d.pair()?;
            return (source < preview.turn).then(|| (a.to_string(), b.to_string()));
        }
        let (a, b, source) = preview.active?;
        (preview.asked && source < preview.turn).then_some((a, b))
    }

    /// Current content spans (half-open whitespace indices) and request turn.
    pub fn choice_spans(&self) -> Option<([usize; 4], u64)> {
        self.choices.as_ref()?.frame.spans
    }

    /// Open alternatives in mention order and the original user turn.
    pub fn choice_evidence(&self) -> Option<(&str, &str, u64)> {
        let state = self.choices.as_ref()?;
        if let Some(d) = &state.decision {
            return d.pair();
        }
        let (a, b, turn) = state.active.as_ref()?;
        state.asked.then_some((a, b, *turn))
    }
}

impl super::MemoryStore {
    pub(super) fn requirement_proposal(&self, text: &str) -> Option<(String, f64, Option<f64>)> {
        let state = self.local.as_ref()?.choices.as_ref()?;
        let mut d = state.decision.clone()?;
        d.advance(text, state.turn + 1);
        let (word, _, _) = d.proof()?;
        // Project one supported head with the existing lexical information.
        // A choice does not teach a personal preference.
        let support = self.action_information(word)?;
        Some((word.into(), support, None))
    }
}

#[cfg(test)]
mod tests {
    use super::super::Local;

    #[test]
    fn recipient_and_topic_changes_interrupt_ellipsis() {
        for interruption in [
            "The bus is late.",
            "Nora, which one would you choose?",
            "Would you choose one for Mara?",
            "Pick one for the customer.",
            "Would you choose olive or walnut for them?",
            "Would you choose the dry route or the steep hill?",
            "Which train would you take?",
        ] {
            let mut chat = Local::default();
            chat.freeze_weights();
            chat.carry_choices();
            let state = chat.choices.as_mut().unwrap();
            state.observe("I am deciding between a train and a bus.");
            state.observe("I am deciding between tea and coffee.");
            state.observe(interruption);
            assert!(chat.choice_evidence().is_none(), "{interruption}");
            assert!(
                chat.prior_options("Which one would you pick?").is_none(),
                "{interruption}"
            );
        }
    }

    #[test]
    fn compare_only_like_heads_and_keep_source_order() {
        for (text, pair) in [
            (
                "Would you choose a window seat or an aisle seat?",
                ("window", "aisle"),
            ),
            ("Would you rather use a hammer or a saw?", ("hammer", "saw")),
            ("Would you like the oak or the maple?", ("oak", "maple")),
        ] {
            let mut state = super::Choices::default();
            state.observe(text);
            assert!(state.asked, "{text}");
            assert_eq!(state.active, Some((pair.0.into(), pair.1.into(), 1)));
        }
    }

    #[test]
    fn only_frozen_and_explicitly_enabled_conversations_can_carry() {
        let mut local = Local::default();
        local.carry_choices();
        assert!(local.choices.is_none());
        local.freeze_weights();
        assert!(local.choices.is_none());
        local.track_choices();
        local
            .choices
            .as_mut()
            .unwrap()
            .observe("Would you choose quartz or jade?");
        assert_eq!(local.choice_evidence(), Some(("quartz", "jade", 1)));
        assert!(local.prior_options("Which one would you pick?").is_none());
        local.carry_choices();
        assert!(local
            .prior_options("Would you choose clay or glass?")
            .is_none());
        assert!(local
            .prior_options("Would you pick either for me?")
            .is_none());
        assert_eq!(local.choice_evidence(), Some(("quartz", "jade", 1)));
    }

    #[test]
    fn preview_never_consumes_a_turn_or_borrows_another_presence() {
        let mut conversations = Vec::new();
        for (a, b) in [
            ("feln", "crint"),
            ("crint", "feln"),
            ("azul", "dorado"),
            ("moss", "peat"),
        ] {
            let mut chat = Local::default();
            chat.freeze_weights();
            chat.carry_choices();
            chat.choices
                .as_mut()
                .unwrap()
                .observe(&format!("I'm deciding between {a} and {b}."));
            conversations.push((chat, a, b));
        }
        let ask = "Which one would you pick?";
        for _ in 0..32 {
            for (chat, a, b) in &conversations {
                assert_eq!(
                    chat.prior_options(ask),
                    Some((a.to_string(), b.to_string()))
                );
                assert!(chat.choice_evidence().is_none());
            }
        }
        for (mut chat, a, b) in conversations {
            chat.choices.as_mut().unwrap().observe(ask);
            assert_eq!(chat.choice_evidence(), Some((a, b, 1)));
            assert_eq!(chat.choices.as_ref().unwrap().turn, 2);
            chat.choices
                .as_mut()
                .unwrap()
                .observe("I picked the other one.");
            assert!(chat.prior_options(ask).is_none());
        }
    }
}
