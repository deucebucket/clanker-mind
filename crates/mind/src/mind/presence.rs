//! A participant key identifies the source, while the Presence value itself
//! identifies the conversation. Two simultaneous windows can start independently.
use super::*;
use clanker_memory::{DreamBank, Local};
use std::mem::swap;

/// In-memory conversational state for an isolated trial. Dropping this ends
/// the conversation. No transcript is copied into the long-term weights.
pub struct Presence {
    attempts: expectation::Attempts,
    source: String,
    local: Option<Box<Local>>,
    own: Vadugwi,
    people: BTreeMap<String, Person>,
    last: BTreeMap<String, Last>,
    listener_params: Params,
    estimator: ContagionEstimator,
    #[cfg(feature = "experimental-deliberation")]
    experiences: BTreeMap<String, crate::experiences::Experience>,
}
impl Presence {
    /// Compare the existing score with answered-question freshness offline.
    pub fn track_answers(&mut self) {
        self.local.as_mut().unwrap().track_answers();
    }
    /// Rescore complete, independently generated answers without redundant follow-ups.
    pub fn compete_answers(&mut self) {
        self.local.as_mut().unwrap().compete_answers();
    }
    /// Source turns for this conversation only.
    pub fn answer_sources(&self) -> [u64; 3] {
        self.last
            .get(&self.source)
            .map(|l| l.exchange.sources())
            .unwrap_or_default()
    }

    /// Bind a visitor's stated topic to its referent in this frozen trial.
    pub fn track_topics(&mut self) {
        self.local.as_mut().unwrap().track_topics();
    }
    /// Include the requested topic among search seeds.
    pub fn focus_topic(&mut self) {
        self.local.as_mut().unwrap().focus_topic();
    }
    /// Keep the fixed seed budget while including a bound topic.
    pub fn reserve_topic(&mut self) {
        self.local.as_mut().unwrap().reserve_topic();
    }
    /// Inspect a supported request without treating the question as evidence.
    pub fn prior_topic(&self, text: &str) -> Option<(&str, u64)> {
        self.local.as_ref()?.prior_topic(text)
    }
    /// Keep reviewed word associations in this chat alone.
    pub fn track_meanings(&mut self) {
        self.local.as_mut().unwrap().track_meanings();
    }
    /// Enable grounded naming only for this isolated chat.
    pub fn ground_names(&mut self) {
        self.local.as_mut().unwrap().ground_names();
    }
    /// Compare single values on their reviewed relation in isolated trials.
    pub fn name_slot(&mut self) {
        self.local.as_mut().unwrap().name_slot();
    }
    /// Require matching subject and object on reviewed relations.
    pub fn check_name_direction(&mut self) {
        self.local.as_mut().unwrap().check_name_direction();
    }
    /// Keep reviewed verb transformations in this presence only.
    pub fn event_school(&mut self, lessons: &str) -> bool {
        self.local.as_mut().unwrap().event_school(lessons)
    }
    /// Compare relative heads learned from reviewed naming requests.
    pub fn check_event_target(&mut self) -> bool {
        self.local.as_mut().unwrap().check_event_target()
    }
    /// Learn role questions without retaining the lessons.
    pub fn argument_school(&mut self, data: &str, weighted: bool) -> bool {
        self.local.as_mut().unwrap().argument_school(data, weighted)
    }
    /// Compare reviewed verb spellings in an isolated scoring trial.
    pub fn support_action_forms(&mut self, data: &str) -> bool {
        self.local.as_mut().unwrap().support_action_forms(data)
    }
    /// Load source contrasts for this isolated conversation.
    pub fn commitment_school(&mut self, data: &str) -> bool {
        self.local.as_mut().unwrap().commitment_school(data)
    }
    /// Inspect the latest local source challenge without storing a quotation.
    pub fn challenged_source(&self, label: &str) -> Option<(u64, u64, u64)> {
        self.local.as_ref()?.challenged_source(label)
    }
    /// Keep a reviewed event available for indirect questions in this presence.
    pub fn follow_reviewed_events(&mut self) {
        self.local.as_mut().unwrap().follow_reviewed_events();
    }
    /// Enable temporary visitor testimony only in a frozen experiment.
    pub fn ordinary_reports(&mut self, forms: &str, questions: &str) -> bool {
        self.local
            .as_mut()
            .is_some_and(|l| l.ordinary_reports(forms, questions))
    }
    /// Enable the frozen modifier comparison.
    pub fn report_details(&mut self, rotations: &str) -> bool {
        self.local
            .as_mut()
            .is_some_and(|l| l.report_details(rotations))
    }
    /// Allow a supported comment to accompany a participant request.
    pub fn appraisals(&mut self, lessons: &str) -> bool {
        self.local.as_mut().is_some_and(|l| l.appraisals(lessons))
    }
    /// Compare direct observation cues and linked locations offline.
    pub fn observations(&mut self, direct: &str, links: &str) -> bool {
        self.local
            .as_mut()
            .is_some_and(|l| l.observations(direct, links))
    }
    /// Enable whole paragraphs in the frozen report experiment.
    pub fn paragraph_reports(&mut self) -> bool {
        self.local.as_mut().is_some_and(|l| l.paragraph_reports())
    }
    /// Learn scope changes in frozen question trials.
    pub fn scope_questions(&mut self, examples: &str) -> bool {
        self.local
            .as_mut()
            .is_some_and(|l| l.scope_questions(examples))
    }
    /// Inspect a local participant without treating the report as a reviewed fact.
    pub fn ordinary_argument(&self, question: &str) -> Option<(&str, u64, usize)> {
        self.local.as_ref()?.ordinary_argument(question)
    }
    /// Inspect a single event participant before the visitor turn commits.
    pub fn reviewed_argument(&self, question: &str) -> Option<(&str, u64, usize)> {
        self.local.as_ref()?.reviewed_argument(question)
    }
    /// Compare different requests about the same subject in an offline trial.
    pub fn naming_lesson(&mut self, id: u64, naming: &str, other: &str) -> bool {
        self.local
            .as_mut()
            .unwrap()
            .naming_lesson(id, naming, other)
    }
    /// Inspect the anonymous source turn and evidence before a trial.
    pub fn reviewed_name(&self, question: &str) -> Option<(&str, u64, usize)> {
        self.local.as_ref()?.reviewed_name(question)
    }
    /// Review a single term without supplying any target answer.
    pub fn review_meaning(&mut self, term: &str, turn: u64, revision: u64, accept: bool) -> bool {
        self.local
            .as_mut()
            .unwrap()
            .review_meaning(term, turn, revision, accept)
    }
    /// Reject unsupported first-person possession claims in frozen trials.
    pub fn guard_possessions(&mut self) {
        self.local.as_mut().unwrap().guard_possessions();
    }
    /// Inspect the same turn constraint used for selection.
    pub fn ownership_guard(&self, text: &str) -> clanker_memory::OwnershipGuard {
        self.local.as_ref().unwrap().ownership_guard(text)
    }
    /// Read-only tracking of alternatives and the source turn.
    pub fn track_choices(&mut self) {
        self.local.as_mut().unwrap().track_choices();
    }
    /// Enable source-backed option comparison in frozen chat.
    pub fn track_requirements(&mut self) {
        self.local.as_mut().unwrap().track_requirements();
    }
    /// Unresolved option, resource (empty for an unknown requirement)
    /// and source turn, only for the current request.
    pub fn choice_gaps(&self) -> Vec<(&str, &str, u64)> {
        self.local
            .as_ref()
            .map(|l| l.choice_gaps())
            .unwrap_or_default()
    }
    /// Role targets for read-only comparison with the learned question graph.
    pub fn question_targets(&self) -> Vec<(&str, clanker_memory::QuestionRole)> {
        self.local
            .as_ref()
            .map(|l| l.question_targets())
            .unwrap_or_default()
    }
    /// Inspect the support for a provisional option.
    pub fn choice_proof(&self) -> Option<(&str, u64, Vec<u64>)> {
        self.local.as_ref()?.choice_proof()
    }
    /// Feed resolved earlier alternatives to the existing word pull in a frozen trial.
    pub fn carry_choices(&mut self) {
        self.local.as_mut().unwrap().carry_choices();
    }
    /// Observe the experimental reader without changing the draft search.
    pub fn choice_spans(&self) -> Option<([usize; 4], u64)> {
        self.local.as_ref()?.choice_spans()
    }
    /// Open alternatives in mention order and the original user turn.
    pub fn choice_evidence(&self) -> Option<(&str, &str, u64)> {
        self.local.as_ref()?.choice_evidence()
    }
    /// Track explicitly reported predicates in this chat only.
    pub fn enable_reports(&mut self) {
        self.local.as_mut().unwrap().enable_reports();
    }
    /// Enable checked report challengers in a frozen trial only.
    pub fn compete_reports(&mut self) {
        self.local.as_mut().unwrap().compete_reports();
    }
    /// Test report eligibility before fluency in a frozen conversation.
    pub fn prefer_reports(&mut self) {
        self.local.as_mut().unwrap().prefer_reports();
    }
    /// Preview current discussion boundaries before scoring frozen drafts.
    pub fn guard_reports(&mut self) {
        self.local.as_mut().unwrap().guard_reports();
    }
    /// Observe missing reports without changing selection.
    pub fn track_inquiry(&mut self) {
        self.local.as_mut().unwrap().track_inquiry();
    }
    /// Run the disposable event-specific report experiment.
    pub fn bind_events(&mut self) {
        self.local.as_mut().unwrap().bind_events();
    }
    /// Current shadow status for this conversation only.
    pub fn inquiry(&self) -> clanker_memory::Inquiry {
        self.local.as_ref().unwrap().inquiry()
    }
    /// Inspect the user act after the ordinary turn commits.
    pub fn declined_now(&self) -> bool {
        self.local.as_ref().is_some_and(|l| l.declined_now())
    }
    /// A declined, disputed or withdrawn report is not an invitation to ask.
    pub fn report_gap_open(&self) -> bool {
        self.local.as_ref().is_some_and(|l| l.report_gap_open())
    }
    /// A matched self-report is evidence for recall, never a generated answer.
    pub fn state_report(&self) -> Option<&clanker_memory::StateReport> {
        self.local.as_ref()?.state_report()
    }
    /// Use reviewed predicate contrasts in this frozen conversation.
    pub fn use_attributes(&mut self, school: &clanker_memory::Attributes) {
        self.local.as_mut().unwrap().use_attributes(school);
    }
    /// Start with a reviewed verb-form school snapshot.
    pub fn use_forms(&mut self, forms: &clanker_memory::PastForms) {
        self.local.as_mut().unwrap().use_forms(forms);
    }
    /// Current direct conflicts with explicitly initialized self attributes.
    pub fn disagreements(&self) -> &[clanker_memory::Disagreement] {
        self.local.as_ref().unwrap().disagreements()
    }
    /// Index explicit actor reports in this chat only.
    pub fn enable_roles(&mut self) {
        self.local.as_mut().unwrap().enable_roles();
    }
    /// Inspect the evidence for the last role query.
    pub fn role_receipt(&self) -> Option<&clanker_memory::RoleReceipt> {
        self.local.as_ref()?.role_receipt()
    }
    /// Keep the subject, reported slots, prior turns and mood in play while
    /// suspending word-link and listener model training for this conversation.
    pub fn freeze_weights(&mut self) {
        self.local.as_mut().unwrap().freeze_weights();
    }
    /// Check overlapping role evidence across visitor turns on frozen copies.
    pub fn track_thread_roles(&mut self) {
        self.local.as_mut().unwrap().track_thread_roles();
    }
    /// Track visitor-only subject weights in an isolated frozen conversation.
    pub fn track_subject(&mut self) {
        self.local.as_mut().unwrap().track_subject();
    }
    /// Trace the original limit (zero) or set a budget on a frozen copy.
    pub fn trace_search_work(&mut self, work: usize) {
        self.local.as_mut().unwrap().trace_search_work(work);
    }
    /// Explicit review of a transferable pair already witnessed in this chat.
    pub fn review_pair(&self, bank: &mut DreamBank, a: &str, b: &str) -> bool {
        self.local
            .as_ref()
            .is_some_and(|local| local.review(bank, &self.source, a, b))
    }
    fn exchange<R: Reader>(&mut self, mind: &mut Mind<R>, bank: &DreamBank) {
        mind.store.exchange_local(&mut self.local, bank);
        swap(&mut self.own, &mut mind.own);
        swap(&mut self.people, &mut mind.people);
        swap(&mut self.last, &mut mind.last);
        swap(&mut self.estimator, &mut mind.estimator);
        swap(&mut self.listener_params, &mut mind.listener_params);
        #[cfg(feature = "experimental-deliberation")]
        swap(&mut self.experiences, &mut mind.experiences);
    }
}

impl<R: Reader> Mind<R> {
    /// Start a new chat from the shared disposition and the existing person's
    /// prior. Supply an independent source identifier, never a display name.
    pub fn presence(&self, source: &str) -> Presence {
        Presence {
            attempts: expectation::Attempts::default(),
            source: source.into(),
            local: Some(Box::default()),
            own: self.own,
            people: self
                .people
                .get_key_value(source)
                .map(|(k, v)| (k.clone(), *v))
                .into_iter()
                .collect(),
            last: BTreeMap::new(),
            listener_params: self.listener_params.clone(),
            estimator: self.estimator.clone(),
            #[cfg(feature = "experimental-deliberation")]
            experiences: BTreeMap::new(),
        }
    }

    /// Run the regular turn using this conversation's active state. The voice,
    /// parser, disposition and learned web are shared. No write to either
    /// sidecar is performed, even if a reader fails during draft evaluation.
    pub fn hear_present(
        &mut self,
        chat: &mut Presence,
        bank: &DreamBank,
        text: &str,
    ) -> io::Result<Reply> {
        let before = (
            chat.own,
            chat.people.clone(),
            chat.last.clone(),
            chat.estimator.clone(),
            chat.listener_params.clone(),
        );
        chat.exchange(self, bank);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.hear(&chat.source, text)
        }));
        chat.exchange(self, bank);
        if !matches!(&result, Ok(Ok(_))) {
            (
                chat.own,
                chat.people,
                chat.last,
                chat.estimator,
                chat.listener_params,
            ) = before;
        }
        result.unwrap_or_else(|payload| std::panic::resume_unwind(payload))
    }
}

mod expectation;
pub use expectation::Forecast;
