use crate::model::{Command, Snapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Initial,
    AwaitMenu,
    AwaitSelection,
    AwaitDraft,
    AwaitManualTarget,
    Finished,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Type,
    Select,
    Accept,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Wait,
    Act(Action),
    TargetRequired,
    CollectDraftObserved,
    TargetDraftObserved,
    Stop(&'static str),
    Inactive,
}

pub struct Preparation {
    pub command: Command,
    pub phase: Phase,
}

impl Preparation {
    pub fn new(command: Command) -> Self {
        Self { command, phase: Phase::Initial }
    }

    pub fn active(&self) -> bool {
        !matches!(self.phase, Phase::Finished | Phase::Stopped)
    }

    pub fn stop(&mut self, reason: &'static str) -> Outcome {
        self.phase = Phase::Stopped;
        Outcome::Stop(reason)
    }

    // The caller records a successful API request, never assumes UI success.
    // Every subsequent transition is driven by an independently read snapshot.
    pub fn action_result(&mut self, action: Action, success: bool) -> Outcome {
        if !self.active() { return Outcome::Inactive; }
        if !success { return self.stop("control request failed or was refused"); }
        self.phase = match (self.phase, action) {
            (Phase::Initial, Action::Type) => Phase::AwaitMenu,
            (Phase::AwaitMenu, Action::Select) => Phase::AwaitSelection,
            (Phase::AwaitMenu | Phase::AwaitSelection, Action::Accept) => Phase::AwaitDraft,
            _ => return self.stop("invalid control transition"),
        };
        Outcome::Wait
    }

    pub fn observe(&mut self, s: &Snapshot, expected_name: &str) -> Outcome {
        if !self.active() { return Outcome::Inactive; }
        if s.composer_name != expected_name { return self.stop("composer changed"); }
        if s.read_only || s.document.as_ref() != Some(&s.value) {
            return self.stop("unwritable composer or inconsistent text readings");
        }
        let no_slash_menu = s.suggestions.is_empty();
        match self.phase {
            Phase::Initial => {
                if !s.value.is_empty() || !no_slash_menu {
                    return self.stop("existing draft or menu; left untouched");
                }
                if !s.focused { return self.stop("empty composer not focused at start"); }
                Outcome::Act(Action::Type)
            }
            Phase::AwaitMenu | Phase::AwaitSelection => {
                if s.value.is_empty() { return self.stop("draft cleared"); }
                if s.value != self.command.text() {
                    if self.phase == Phase::AwaitMenu && self.command.text().starts_with(&s.value) {
                        return Outcome::Wait;
                    }
                    return self.stop("unexpected draft before command acceptance");
                }
                let mut matching = s.suggestions.iter().filter(|c| self.command.matches(&c.name));
                let Some(candidate) = matching.next() else { return Outcome::Wait; };
                if matching.next().is_some() { return self.stop("ambiguous command label"); }
                if candidate.container.is_none() { return self.stop("unverified selection container"); }
                let selected_count = s.suggestions.iter().filter(|c| c.selected).count();
                if selected_count > 1 { return self.stop("ambiguous selected item"); }
                if candidate.selected && selected_count == 1 {
                    Outcome::Act(Action::Accept)
                } else if self.phase == Phase::AwaitMenu {
                    Outcome::Act(Action::Select)
                } else {
                    Outcome::Wait
                }
            }
            Phase::AwaitDraft => {
                if self.command.draft_observed(&s.value) && no_slash_menu {
                    match self.command {
                        Command::Collect => {
                            if !s.focused { return Outcome::Wait; }
                            self.phase = Phase::Finished;
                            Outcome::CollectDraftObserved
                        }
                        Command::Throw => {
                            self.phase = Phase::AwaitManualTarget;
                            Outcome::TargetRequired
                        }
                    }
                } else if s.value == self.command.text() {
                    Outcome::Wait
                } else {
                    self.stop("unexpected draft after Tab")
                }
            }
            Phase::AwaitManualTarget => {
                // Read-only from this point. Never select a user or accept the target.
                let Some(target) = s.value.strip_prefix("/throw target:") else {
                    return self.stop("target draft cleared or replaced");
                };
                if no_slash_menu && s.argument_lists.is_empty() && s.focused
                    && target.strip_prefix('@').is_some_and(|t| !t.trim().is_empty()) {
                    self.phase = Phase::Finished;
                    Outcome::TargetDraftObserved
                } else {
                    Outcome::Wait
                }
            }
            Phase::Finished | Phase::Stopped => Outcome::Inactive,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ArgumentList, Suggestion};

    fn sample(value: &str) -> Snapshot {
        Snapshot {
            composer_name: "test".into(), focused: true, read_only: false,
            value: value.into(), document: Some(value.into()),
            suggestions: vec![], argument_lists: vec![],
        }
    }

    fn menu(command: Command, selected: bool) -> Snapshot {
        let mut s = sample(command.text());
        s.focused = false;
        s.suggestions.push(Suggestion {
            name: format!("{} description Snowball Bot", command.text()),
            selected, container: Some("commands".into()),
        });
        s
    }

    fn started(command: Command) -> Preparation {
        let mut p = Preparation::new(command);
        assert_eq!(p.observe(&sample(""), "test"), Outcome::Act(Action::Type));
        assert_eq!(p.action_result(Action::Type, true), Outcome::Wait);
        p
    }

    fn accepted(command: Command) -> Preparation {
        let mut p = started(command);
        assert_eq!(p.observe(&menu(command, true), "test"), Outcome::Act(Action::Accept));
        p.action_result(Action::Accept, true);
        p
    }

    #[test]
    fn collect_observed_then_inert() {
        let mut p = accepted(Command::Collect);
        assert_eq!(p.observe(&sample("/collect "), "test"), Outcome::CollectDraftObserved);
        assert_eq!(p.observe(&sample(""), "test"), Outcome::Inactive);
    }

    #[test]
    fn throw_waits_for_manual_target_and_closed_picker() {
        let mut p = accepted(Command::Throw);
        let mut s = sample("/throw target:");
        s.focused = false;
        assert_eq!(p.observe(&s, "test"), Outcome::TargetRequired);
        s = sample("/throw target:@Example");
        s.argument_lists.push(ArgumentList { container: "members".into(), visible_items: 1, selected_items: 1 });
        assert_eq!(p.observe(&s, "test"), Outcome::Wait);
        s.argument_lists.clear();
        assert_eq!(p.observe(&s, "test"), Outcome::TargetDraftObserved);
        assert_eq!(p.observe(&sample(""), "test"), Outcome::Inactive);
    }

    #[test]
    fn existing_draft_permanently_disarms() {
        let mut p = Preparation::new(Command::Throw);
        assert!(matches!(p.observe(&sample("/throw target:"), "test"), Outcome::Stop(_)));
        assert_eq!(p.observe(&sample(""), "test"), Outcome::Inactive);
    }

    #[test]
    fn wrong_channel_disarms() {
        let mut p = Preparation::new(Command::Throw);
        assert!(matches!(p.observe(&sample(""), "different"), Outcome::Stop(_)));
    }

    #[test]
    fn focus_missing_disarms_initially() {
        let mut s = sample("");
        s.focused = false;
        let mut p = Preparation::new(Command::Collect);
        assert!(matches!(p.observe(&s, "test"), Outcome::Stop(_)));
    }

    #[test]
    fn inconsistent_snapshot_disarms() {
        let mut s = sample("");
        s.document = None;
        let mut p = Preparation::new(Command::Collect);
        assert!(matches!(p.observe(&s, "test"), Outcome::Stop(_)));
    }

    #[test]
    fn readonly_disarms() {
        let mut s = sample("");
        s.read_only = true;
        let mut p = Preparation::new(Command::Collect);
        assert!(matches!(p.observe(&s, "test"), Outcome::Stop(_)));
    }

    #[test]
    fn cancelled_input_is_not_restarted() {
        let mut p = started(Command::Throw);
        assert!(matches!(p.observe(&sample(""), "test"), Outcome::Stop(_)));
        assert_eq!(p.observe(&sample(""), "test"), Outcome::Inactive);
    }

    #[test]
    fn partial_input_is_wait_only() {
        let mut p = started(Command::Collect);
        assert_eq!(p.observe(&sample("/col"), "test"), Outcome::Wait);
        assert!(matches!(p.observe(&sample("/other"), "test"), Outcome::Stop(_)));
    }

    #[test]
    fn duplicate_command_is_rejected() {
        let mut p = started(Command::Collect);
        let mut s = menu(Command::Collect, true);
        s.suggestions.push(s.suggestions[0].clone());
        assert!(matches!(p.observe(&s, "test"), Outcome::Stop(_)));
    }

    #[test]
    fn unverified_container_disarms() {
        let mut p = started(Command::Throw);
        let mut s = menu(Command::Throw, true);
        s.suggestions[0].container = None;
        assert!(matches!(p.observe(&s, "test"), Outcome::Stop(_)));
    }

    #[test]
    fn selection_is_requested_once_then_observed() {
        let mut p = started(Command::Throw);
        assert_eq!(p.observe(&menu(Command::Throw, false), "test"), Outcome::Act(Action::Select));
        p.action_result(Action::Select, true);
        assert_eq!(p.observe(&menu(Command::Throw, false), "test"), Outcome::Wait);
        assert_eq!(p.observe(&menu(Command::Throw, true), "test"), Outcome::Act(Action::Accept));
    }

    #[test]
    fn failed_action_disarms() {
        let mut p = Preparation::new(Command::Collect);
        assert!(matches!(p.action_result(Action::Type, false), Outcome::Stop(_)));
        assert_eq!(p.observe(&sample(""), "test"), Outcome::Inactive);
    }

    #[test]
    fn cannot_skip_to_draft_before_acceptance() {
        let mut p = started(Command::Throw);
        assert!(matches!(p.observe(&sample("/throw target:"), "test"), Outcome::Stop(_)));
    }

    #[test]
    fn manual_target_cancel_disarms() {
        let mut p = accepted(Command::Throw);
        assert_eq!(p.observe(&sample("/throw target:"), "test"), Outcome::TargetRequired);
        assert!(matches!(p.observe(&sample(""), "test"), Outcome::Stop(_)));
    }

    #[test]
    fn plain_text_target_not_accepted_as_mention_like() {
        let mut p = accepted(Command::Throw);
        p.observe(&sample("/throw target:"), "test");
        assert_eq!(p.observe(&sample("/throw target:Example"), "test"), Outcome::Wait);
        assert_eq!(p.observe(&sample("/throw target:@"), "test"), Outcome::Wait);
    }
}
