use super::*;
type Pair = (String, String);
type Link = (String, String, String);
#[derive(Default)]
pub(super) struct Observations {
    pub(super) direct: BTreeMap<Pair, BTreeSet<String>>,
    locations: BTreeMap<Link, BTreeSet<String>>,
}

impl School {
    // Locate the action in an observed bare infinitive. Preserve articles
    // and any event scope for the ordinary participant analysis.
    fn observed(&self, mut ws: Vec<String>, base: &Weights) -> Option<(Pair, Report)> {
        let [speaker, cue, m, _, verb, n, ..] = ws.as_slice() else {
            return None;
        };
        if !article(m) || !article(n) {
            return None;
        }
        let prefix = (speaker.clone(), cue.clone());
        ws[4] = self.past.get(verb)?.clone();
        Some((prefix, self.analyse(ws.split_off(2), base)?))
    }
    pub(super) fn observation(&self, ws: Vec<String>, base: &Weights) -> Option<Report> {
        let (prefix, report) = self.observed(ws, base)?;
        (self.observations.direct.get(&prefix)?.len() >= 2).then_some(report)
    }
    fn linked(&self, text: &str, prior: &Focus, base: &Weights) -> Option<(Link, Report)> {
        let (front, rest) = text.split_once(',')?;
        let link = front.trim().to_lowercase();
        let ((_, previous), (_, scope, details)) = prior;
        if !self.links.contains(&link) || *details != Details::default() {
            return None;
        }
        let (from, place) = scope.as_ref()?.split_once(':')?;
        if from == link || !self.links.contains(from) {
            return None;
        }
        let mut ws = tokens(rest, '.')?;
        let [m, _, _, n, cue, object] = ws.as_slice() else {
            return None;
        };
        if !article(m) || !article(n) || object != previous {
            return None;
        }
        let key = (from.to_string(), link.clone(), cue.clone());
        ws.remove(4);
        let (action, actor, t, d) = self.analyse(ws, base)?;
        if t.is_some() || d != Details::default() || action.1 != *previous {
            return None;
        }
        Some((key, (action, actor, Some(format!("{link}:{place}")), d)))
    }
    pub(in super::super) fn continuation(
        &self,
        text: &str,
        prior: &Focus,
        base: &Weights,
    ) -> Option<Report> {
        let (key, report) = self.linked(text, prior, base)?;
        (self.observations.locations.get(&key)?.len() >= 2).then_some(report)
    }
    fn lessons(&self, direct: &str, links: &str) -> Option<Observations> {
        let mut rules = Observations::default();
        let base = Weights::default();
        for row in direct.lines() {
            let (input, meaning) = row.split_once('\t')?;
            let (cue, parsed) = self.observed(tokens(input, '.')?, &base)?;
            let (key, name, scope) = self.read(meaning)?;
            if parsed != (key.clone(), name, scope, Details::default()) {
                return None;
            }
            rules.direct.entry(cue).or_default().insert(key.0);
        }
        for row in links.lines() {
            let parts: Vec<_> = row.split('\t').collect();
            let [first, short, full] = parts.as_slice() else {
                return None;
            };
            let (key, name, time, d) = self.analyse(tokens(first, '.')?, &base)?;
            let (cue, report) = self.linked(short, &(key, (name, time, d)), &base)?;
            if report != self.analyse(tokens(full, '.')?, &base)? {
                return None;
            }
            rules.locations.entry(cue).or_default().insert(report.0 .0);
        }
        (!rules.direct.is_empty() && !rules.locations.is_empty()).then_some(rules)
    }
}
impl Local {
    /// Learn only from reviewed alignments before a frozen conversation.
    pub fn observations(&mut self, direct: &str, links: &str) -> bool {
        if self.roles.turn != 0 || !self.roles.paragraphs {
            return false;
        }
        let Some(school) = self.roles.ordinary.as_mut() else {
            return false;
        };
        let Some(rules) = school.lessons(direct, links) else {
            return false;
        };
        school.observations = rules;
        true
    }
}
