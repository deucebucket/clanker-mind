//! Temporary parts of a turn. Only ownership and source numbers survive.
//! This experiment never promotes a check-in to a shared fact.
use clanker_memory::MemoryStore;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Conversation role of one part of the input.
pub enum Function {
    /// Salutation.
    Greeting,
    /// Asks about the other participant now.
    CheckIn,
    /// Redirects a question to the other party.
    Reciprocal,
    /// First person report or a short answer in context.
    State,
    /// A social acknowledgment does not introduce another subject.
    Acknowledgment,
    /// An aside qualifying a statement without changing its subject.
    Qualifier,
    /// The speaker flags an outstanding request.
    Reminder,
    /// A request to revisit the state or explicit change in period.
    Reopen,
    /// Marks a contrasting clause.
    Contrast,
    /// Other interrogative.
    Question,
    /// Other clause.
    Statement,
    /// Ownership is not established.
    Uncertain,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// A role located in the original turn.
pub struct Part {
    /// Half-open UTF-8 byte range in this turn, excluding punctuation.
    pub span: std::ops::Range<usize>,
    /// This span’s contribution to the turn.
    pub function: Function,
}

fn state(bank: &MemoryStore, words: &[&str], short: bool) -> bool {
    let body = match words {
        ["i", "am" | "feel", rest @ ..] | ["i'm" | "im", rest @ ..] => rest,
        _ if short => words,
        _ => return false,
    };
    let body = match body {
        ["doing" | "feeling", rest @ ..] => rest,
        _ => body,
    };
    let body = body.strip_prefix(&["not"]).unwrap_or(body);
    let body = match body {
        ["pretty" | "really" | "very" | "quite", rest @ ..] => rest,
        _ => body,
    };
    let body = match body {
        [rest @ .., "right", "now"] | [rest @ .., "today" | "now"] => rest,
        _ => body,
    };
    let [word] = body else { return false };
    if matches!(
        *word,
        "sure" | "certain" | "unsure" | "maybe" | "here" | "there" | "ready" | "sorry"
    ) {
        return false;
    }
    let (support, kinds, against) = bank.state_evidence(word);
    kinds >= 2 && support > against
}

fn interpret(bank: &MemoryStore, segment: &str, q: bool, short: bool) -> Function {
    let lower = segment.to_lowercase().replace('’', "'");
    let words = lower.split_whitespace().collect::<Vec<_>>();
    let ws = words.as_slice();
    let uncertain = ws.iter().any(|w| {
        matches!(
            *w,
            "if" | "unless"
                | "suppose"
                | "pretend"
                | "imagine"
                | "said"
                | "told"
                | "wrote"
                | "asked"
                | "quoted"
        )
    });
    if uncertain && ws != ["i", "suppose"] {
        return Function::Uncertain;
    }
    if matches!(
        ws,
        ["thanks"] | ["thank", "you"] | ["thanks", "for", "asking"] | ["thanks", "though"]
    ) {
        return Function::Acknowledgment;
    }
    if matches!(
        ws,
        ["you", "didn't" | "didnt" | "never", "answer", ..]
            | ["you", "missed", "my" | "the", "question", ..]
    ) {
        return Function::Reminder;
    }
    if matches!(
        ws,
        ["i", "guess" | "suppose" | "think" | "believe"]
            | ["actually" | "really" | "honestly" | "anyway" | "perhaps" | "though"]
    ) {
        return Function::Qualifier;
    }
    let request = ws.strip_prefix(&["please"]).unwrap_or(ws);
    let request = match request {
        ["could" | "can" | "would" | "will", "you", rest @ ..] => rest,
        other => other,
    };
    if matches!(
        request,
        ["ask", "me" | "how", .., "again"]
            | ["check", "in", .., "again"]
            | ["let's" | "lets", "start", "over"]
    ) || matches!(
        ws,
        ["it's" | "its", "a", "new", "day" | "week"]
            | ["things", "have", "changed", ..]
            | ["my", "mood", "has", "changed", ..]
    ) {
        return Function::Reopen;
    }
    match ws {
        ["hey" | "hello" | "hi" | "hiya"] | ["good", "morning" | "evening" | "afternoon"] => {
            Function::Greeting
        }
        ["how", "are", "you"]
        | ["how", "are", "you", "doing" | "feeling"]
        | ["how's" | "hows", "it", "going"]
        | ["how", "is", "it", "going"]
        | ["how", "do", "you", "feel"] => Function::CheckIn,
        ["how" | "what", "about", "you"] | ["and", "you"] if q => Function::Reciprocal,
        _ if q => Function::Question,
        _ if state(bank, &words, short) => Function::State,
        _ => Function::Statement,
    }
}

/// Decompose once, without discarding the original input to the mind.
pub fn parts(bank: &MemoryStore, text: &str, short: bool) -> Vec<Part> {
    let mut out = Vec::new();
    // With ambiguous boundaries don't bind a quoted or hypothetical speaker
    // to the visitor. Keep the original span available for other readers.
    if text.contains(['"', '“', '”', '‘', '«', '»'])
        || text
            .split_whitespace()
            .any(|w| w.starts_with('\'') || w.ends_with('\''))
    {
        return vec![Part {
            span: 0..text.len(),
            function: Function::Uncertain,
        }];
    }
    let mut start = 0;
    let mut uncertain = false;
    for segment in text.split_inclusive(['.', ',', '?', '!', ';', ':', '—', '\n']) {
        let end = start + segment.len();
        let first_part = out.len();
        let trimmed = segment
            .trim_end_matches(['.', ',', '?', '!', ';', ':', '—', '\n'])
            .trim();
        if !trimmed.is_empty() {
            let first = start + segment.len() - segment.trim_start().len();
            let stop = first + trimmed.len();
            let mut cursor = first;
            let mut mark = first;
            for w in trimmed.split_whitespace() {
                let at = cursor + text[cursor..stop].find(w).expect("source word");
                cursor = at + w.len();
                let lower = w.to_lowercase();
                let contrast = matches!(lower.as_str(), "but" | "yet" | "however");
                let greeting =
                    at == first && matches!(lower.as_str(), "hey" | "hi" | "hello" | "hiya");
                if contrast || greeting {
                    if mark < at {
                        let phrase = text[mark..at].trim();
                        if !phrase.is_empty() {
                            out.push(Part {
                                span: mark..mark + phrase.len(),
                                function: interpret(bank, phrase, false, short && out.is_empty()),
                            });
                        }
                    }
                    out.push(Part {
                        span: at..cursor,
                        function: if greeting {
                            Function::Greeting
                        } else {
                            Function::Contrast
                        },
                    });
                    mark = stop - text[cursor..stop].trim_start().len();
                }
            }
            if mark < stop {
                let phrase = &text[mark..stop];
                let answer = short && out.iter().all(|p| p.function == Function::Greeting);
                out.push(Part {
                    span: mark..stop,
                    function: interpret(bank, phrase, segment.ends_with('?'), answer),
                });
            }
        }
        for part in &mut out[first_part..] {
            // A detached discourse opener supplies no answer on its own.
            if segment.ends_with(',')
                && !text[end..].trim().is_empty()
                && text[part.span.clone()].eq_ignore_ascii_case("well")
            {
                part.function = Function::Qualifier;
            }
            uncertain |= part.function == Function::Uncertain;
            if uncertain {
                part.function = Function::Uncertain;
            }
        }
        if segment.ends_with(['.', '?', '!', '\n']) {
            uncertain = false;
        }
        start = end;
    }
    out
}

#[derive(Clone, Copy, Default, Debug)]
/// Independent pending questions about each participant.
pub struct Exchange {
    turn: u64,
    /// The visitor asked about the mind. Greeting alone cannot settle it.
    incoming: Option<u64>,
    /// The mind asked about the visitor.
    outgoing: Option<u64>,
    answered: Option<u64>,
    check_in_context: bool,
}

impl Exchange {
    /// Visitor request, mind request and visitor state turns. Zero means absent.
    pub fn sources(&self) -> [u64; 3] {
        [
            self.incoming.unwrap_or(0),
            self.outgoing.unwrap_or(0),
            self.answered.unwrap_or(0),
        ]
    }
    /// Commit one visitor turn and return ephemeral spans.
    pub fn hear(&mut self, bank: &MemoryStore, text: &str) -> Vec<Part> {
        self.turn += 1;
        let roles = parts(bank, text, self.outgoing.is_some());
        let mut current = false;
        let mut reported = false;
        for part in &roles {
            match part.function {
                Function::State => {
                    self.answered = Some(self.turn);
                    self.outgoing = None;
                    current = true;
                    reported = true;
                }
                Function::CheckIn => {
                    self.incoming = Some(self.turn);
                    current = true;
                }
                Function::Reciprocal if reported || self.check_in_context => {
                    self.incoming = Some(self.turn);
                    current = true;
                }
                Function::Reopen => {
                    self.answered = None;
                    self.outgoing = None;
                    current = false;
                    reported = false;
                }
                Function::Question => current = false,
                _ => {}
            }
        }
        self.check_in_context = current;
        if !current && !roles.is_empty() {
            self.outgoing = None;
        }
        roles
    }
    fn scan(&mut self, bank: &MemoryStore, text: &str) -> Option<u64> {
        let mut duplicate = None;
        let mut context = self.check_in_context;
        for part in parts(bank, text, self.incoming.is_some()) {
            match part.function {
                Function::State => {
                    self.incoming = None;
                    context = true;
                }
                Function::CheckIn | Function::Reciprocal
                    if part.function == Function::CheckIn || context =>
                {
                    if let Some(source) = self.answered {
                        duplicate = Some(source);
                    }
                    self.outgoing = Some(self.turn);
                    context = true;
                }
                Function::Question | Function::Statement => context = false,
                _ => {}
            }
        }
        self.check_in_context = context;
        duplicate
    }
    /// A separately closed answer already generated before a redundant
    /// question. Never cut inside a sentence or add a word or an ending.
    pub fn complete_answer<'a>(&self, bank: &MemoryStore, text: &'a str) -> Option<&'a str> {
        if self.incoming.is_none() || self.repeat(bank, text) == 0. {
            return None;
        }
        let roles = parts(bank, text, true);
        let (tail, body) = roles.split_last()?;
        if !matches!(tail.function, Function::CheckIn | Function::Reciprocal)
            || !body.iter().any(|part| part.function == Function::State)
            || body.iter().any(|part| {
                !matches!(
                    part.function,
                    Function::Greeting
                        | Function::Acknowledgment
                        | Function::Qualifier
                        | Function::State
                )
            })
        {
            return None;
        }
        let prefix = text[..tail.span.start].trim_end();
        if !prefix.ends_with(['.', '!']) || prefix.ends_with("...") {
            return None;
        }
        Some(prefix)
    }
    /// Return the freshness of a prior answer without changing any state.
    pub fn repeat(&self, bank: &MemoryStore, text: &str) -> f64 {
        let mut preview = *self;
        preview.scan(bank, text).map_or(0., |source| {
            let weight = super::STALE.powf((self.turn - source) as f64);
            if weight > super::FORGOTTEN {
                weight
            } else {
                0.
            }
        })
    }
    /// Commit only the winning draft.
    pub fn said(&mut self, bank: &MemoryStore, text: &str) {
        self.scan(bank, text);
    }
}
