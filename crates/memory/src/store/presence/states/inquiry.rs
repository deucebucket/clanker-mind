//! A single outstanding speaker-state request per conversation. No generated
//! token, score or predicted user response is an input to this tracker.
use super::*;

// Trial horizon in subsequent user turns, including repeated requests.
const HORIZON: u64 = 3;

/// What happened to a missing state report on this observed turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Inquiry {
    #[default]
    /// No outstanding request.
    Idle,
    /// First request for this tense in the current window.
    Open,
    /// Still missing, suppress repeat questions.
    Waiting,
    /// The prior request is too old for credit.
    Expired,
    /// The participant declined, withdrew or expressed doubt.
    Closed,
    /// An observation matches the requested tense.
    Known,
    /// Report tense differs from the request.
    TimeConflict,
    /// A recent possible report could not be read.
    Unparsed,
    /// A later speaker observation matches the requested tense.
    Supplied,
}

#[derive(Clone, Default)]
pub(super) struct Tracker {
    event_request: Option<(u64, events::Event)>,
    pending: Option<(u64, bool)>,
    event: Inquiry,
}

impl Reports {
    pub(in crate::store) fn advance_inquiry(&mut self, text: &str) {
        if let Some(mut tracker) = self.tracker.take() {
            tracker.event = tracker.step(self, text);
            self.tracker = Some(tracker);
        }
    }
}

impl Tracker {
    fn step(&mut self, reports: &Reports, text: &str) -> Inquiry {
        use Inquiry::*;
        let turn = reports.turn;
        if reports.restricted(text) || reports.declined_now {
            self.pending = None;
            self.event_request = None;
            return Closed;
        }
        if let Some(index) = &reports.events {
            if let Some(key) = events::Event::question(text) {
                self.pending = None;
                if index.get(&key).is_some() {
                    self.event_request = None;
                    return Known;
                }
                if reports.gap != Gap::Unknown {
                    self.event_request = None;
                    return Closed;
                }
                if self
                    .event_request
                    .as_ref()
                    .is_some_and(|(at, prior)| turn - at <= HORIZON && *prior == key)
                {
                    return Waiting;
                }
                self.event_request = Some((turn, key));
                return Open;
            }
            if recall_request(text) {
                self.event_request = None;
            }
            if let Some((at, key)) = &self.event_request {
                if reports.gap != Gap::Unknown {
                    self.event_request = None;
                    return Closed;
                }
                if turn - at > HORIZON {
                    self.event_request = None;
                    return Expired;
                }
                if index.get(key).is_some_and(|r| r.turn == turn) {
                    self.event_request = None;
                    return Supplied;
                }
                return Waiting;
            }
        }
        if reports.gap != Gap::Unknown {
            self.pending = None;
            return Closed;
        }
        let expired = self.pending.is_some_and(|(at, _)| turn - at > HORIZON);
        if expired {
            self.pending = None;
        }
        if recall_request(text) {
            let normalized = text.trim().trim_end_matches('?').to_lowercase();
            let past = normalized
                .split_whitespace()
                .any(|w| matches!(w, "felt" | "was"));
            if reports.last.is_some() {
                return if reports.past == past {
                    Known
                } else {
                    TimeConflict
                };
            }
            // Failure to classify a recent state is not proof of omission.
            if reports.attempted.is_some_and(|at| turn - at <= HORIZON) {
                return Unparsed;
            }
            if self.pending.is_some_and(|(_, time)| time == past) {
                return Waiting;
            }
            self.pending = Some((turn, past));
            return Open;
        }
        if expired {
            return Expired;
        }
        if let Some((_, past)) = self.pending {
            if reports.last.as_ref().is_some_and(|r| r.turn == turn) {
                if reports.past != past {
                    return TimeConflict;
                }
                self.pending = None;
                return Supplied;
            }
            return Waiting;
        }
        Idle
    }
}

impl Local {
    /// Only inspect frozen chats. No change to the ordinary selected draft.
    pub fn track_inquiry(&mut self) {
        if self.frozen && self.reports.tracker.is_none() {
            self.reports.tracker = Some(Tracker::default());
        }
    }

    /// Current shadow status for this conversation only.
    pub fn inquiry(&self) -> Inquiry {
        self.reports
            .tracker
            .as_ref()
            .map(|t| t.event)
            .unwrap_or_default()
    }
}
