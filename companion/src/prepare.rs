use crate::model::{Command, Snapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Initial,
    AwaitMenu,
    AwaitSelection,
    AwaitDraft,
    AwaitManualTarget,
    ReadyToSubmit,
    AwaitClear,
    Finished,
    Stopped,
}

impl Phase {
    // This authorizes only reacquiring a read-only snapshot, not replaying
    // any previously requested input. Keep the existing Preparation state.
    pub fn can_reacquire_before_submit(self, submission_started: bool) -> bool {
        !submission_started && matches!(self,
            Self::Initial | Self::AwaitMenu | Self::AwaitSelection |
            Self::AwaitDraft | Self::AwaitManualTarget | Self::ReadyToSubmit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Type,
    Select,
    Accept,
    Submit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Wait,
    Act(Action),
    TargetRequired,
    CollectDraftObserved,
    TargetDraftObserved,
    SubmissionReady,
    SubmitRequested,
    DraftClearedAfterSubmit,
    Stop(&'static str),
    Inactive,
}

// Shared integrity checks for a snapshot, independent of the command or
// preparation method. Focus and command-specific readiness remain separate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComposerFault { Changed, ReadOnly, Inconsistent }

pub fn composer_integrity(s: &Snapshot, expected: &str) -> Result<(), ComposerFault> {
    if s.composer_name != expected { return Err(ComposerFault::Changed); }
    if s.read_only { return Err(ComposerFault::ReadOnly); }
    if s.document.as_ref() != Some(&s.value) { return Err(ComposerFault::Inconsistent); }
    Ok(())
}

// Read-only setup readiness. Never changes focus, clears a draft, or
// accepts a different composer. Two consecutive ready samples are
// required before the test may bind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupReadiness { Wait, Ready, Stop }

pub fn setup_readiness(s: &Snapshot, expected: &str) -> SetupReadiness {
    if expected.trim().is_empty() || composer_integrity(s, expected).is_err() ||
        !s.value.is_empty() || !s.suggestions.is_empty() || !s.argument_lists.is_empty() {
        return SetupReadiness::Stop;
    }
    if s.focused { SetupReadiness::Ready } else { SetupReadiness::Wait }
}

// A previously cleared draft must still be empty and ready on the current
// observation before settling a result or crossing a recovery boundary.
pub fn result_readiness(s: &Snapshot, expected: &str) -> Result<(), &'static str> {
    match setup_readiness(s, expected) {
        SetupReadiness::Ready => Ok(()),
        SetupReadiness::Wait => Err("composer focus lost while awaiting result"),
        SetupReadiness::Stop => Err("composer changed while awaiting result"),
    }
}

// The index of the release corresponding to the last accepted down
// event in an incomplete adjacent-pair input batch.
pub fn unpaired_release_index(accepted:usize,total:usize)->Option<usize>{
    (total%2==0 && accepted<total && accepted%2==1).then_some(accepted)
}

pub struct Preparation {
    pub command: Command,
    pub phase: Phase,
    send_once: bool,
    ready_draft: Option<String>,
    picker_seen: bool,
}

impl Preparation {
    pub fn new(command: Command) -> Self {
        Self { command, phase: Phase::Initial, send_once: false, ready_draft: None, picker_seen: false }
    }

    pub fn with_send_once(command: Command, send_once: bool) -> Self {
        Self { send_once, ..Self::new(command) }
    }

    fn ready(&mut self, s: &Snapshot, dry_run: Outcome) -> Outcome {
        if self.send_once {
            self.ready_draft = Some(s.value.clone());
            self.phase = Phase::ReadyToSubmit;
            Outcome::SubmissionReady
        } else {
            self.phase = Phase::Finished;
            dry_run
        }
    }

    pub fn active(&self) -> bool {
        !matches!(self.phase, Phase::Finished | Phase::Stopped)
    }

    // Phoenix can report the edit control unfocused while its verified
    // slash picker owns focus. Keep that expected preparation state
    // separate from a genuine interruption. The caller still checks
    // the foreground HWND and exact composer independently.
    pub fn focus_pause_needed(&self, s: &Snapshot) -> bool {
        if s.focused { return false; }
        if s.read_only || s.document.as_ref() != Some(&s.value) { return true; }
        match self.phase {
            Phase::AwaitMenu | Phase::AwaitSelection => {
                let mut matching = s.suggestions.iter().filter(|c| self.command.matches(&c.name));
                let verified_picker = matching.next().is_some_and(|c| c.container.is_some())
                    && matching.next().is_none()
                    && s.suggestions.iter().filter(|c| c.selected).count() <= 1;
                !(s.value == self.command.text() && verified_picker)
            }
            // No control input is permitted by observe() here until
            // the completed draft has regained focus.
            Phase::AwaitDraft if self.command != Command::Throw =>
                !(s.value == self.command.text() || self.command.draft_observed(&s.value)),
            _ => true,
        }
    }

    pub fn stop(&mut self, reason: &'static str) -> Outcome {
        self.phase = Phase::Stopped;
        Outcome::Stop(reason)
    }

    // The caller records a successful API request, never assumes UI success.
    // Every subsequent transition is driven by an independently read snapshot.
    pub fn action_result(&mut self, action: Action, success: bool) -> Outcome {
        if !self.active() { return Outcome::Inactive; }
        if !success {
            return self.stop(if action == Action::Submit { "submission input refused or incomplete; delivery unknown; no retry" } else { "control request failed or was refused" });
        }
        self.phase = match (self.phase, action) {
            (Phase::Initial, Action::Type) => Phase::AwaitMenu,
            (Phase::AwaitMenu, Action::Select) => Phase::AwaitSelection,
            (Phase::AwaitMenu | Phase::AwaitSelection, Action::Accept) => Phase::AwaitDraft,
            (Phase::ReadyToSubmit, Action::Submit) if self.send_once => Phase::AwaitClear,
            _ => return self.stop("invalid control transition"),
        };
        if action == Action::Submit { Outcome::SubmitRequested } else { Outcome::Wait }
    }

    pub fn observe(&mut self, s: &Snapshot, expected_name: &str) -> Outcome {
        if !self.active() { return Outcome::Inactive; }
        match composer_integrity(s, expected_name) {
            Ok(()) => {},
            Err(ComposerFault::Changed) => return self.stop("composer changed"),
            Err(ComposerFault::ReadOnly | ComposerFault::Inconsistent) =>
                return self.stop("unwritable composer or inconsistent text readings"),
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
                        Command::Collect | Command::Stats | Command::Shop => {
                            if !s.focused || !s.argument_lists.is_empty() { return Outcome::Wait; }
                            self.ready(s, Outcome::CollectDraftObserved)
                        }
                        Command::Throw => {
                            self.picker_seen = s.argument_lists.iter().any(|g| g.visible_items > 0 && g.selected_items == 1);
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
                // Never select a user or accept the target automatically.
                let Some(target) = s.value.strip_prefix("/throw target:") else {
                    return self.stop("target draft cleared or replaced");
                };
                self.picker_seen |= s.argument_lists.iter().any(|g| g.visible_items > 0 && g.selected_items == 1);
                if no_slash_menu && s.argument_lists.is_empty() && s.focused
                    && target.strip_prefix('@').is_some_and(|t| !t.trim().is_empty()) {
                    if self.send_once && !self.picker_seen {
                        return self.stop("target picker was not observed; send refused");
                    }
                    self.ready(s, Outcome::TargetDraftObserved)
                } else {
                    Outcome::Wait
                }
            }
            Phase::ReadyToSubmit => {
                if !self.send_once || !s.focused || !no_slash_menu || !s.argument_lists.is_empty()
                    || self.ready_draft.as_ref() != Some(&s.value) {
                    return self.stop("draft or focus changed before submission");
                }
                Outcome::Act(Action::Submit)
            }
            Phase::AwaitClear => {
                if s.value.is_empty() && no_slash_menu && s.argument_lists.is_empty() {
                    self.phase = Phase::Finished;
                    Outcome::DraftClearedAfterSubmit
                } else if self.ready_draft.as_ref() == Some(&s.value) {
                    Outcome::Wait
                } else {
                    self.stop("draft changed after submission request; delivery unknown")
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
    fn pre_submit_reacquisition_excludes_uncertain_delivery() {
        for phase in [Phase::Initial, Phase::AwaitMenu, Phase::AwaitSelection,
            Phase::AwaitDraft, Phase::AwaitManualTarget, Phase::ReadyToSubmit] {
            assert!(phase.can_reacquire_before_submit(false));
            assert!(!phase.can_reacquire_before_submit(true));
        }
        for phase in [Phase::AwaitClear, Phase::Finished, Phase::Stopped] {
            assert!(!phase.can_reacquire_before_submit(false));
            assert!(!phase.can_reacquire_before_submit(true));
        }
    }

    #[test]
    fn release_only_unpaired_input(){
        for n in 0..=7 {
            assert_eq!(unpaired_release_index(n,6),match n{1|3|5=>Some(n),_=>None});
        }
        assert_eq!(unpaired_release_index(1,3),None);
        assert_eq!(unpaired_release_index(0,0),None);
    }

    #[test]
    fn composer_integrity_is_independent_of_command_and_focus() {
        for draft in ["", "/collect ", "/throw target:@fixture"] {
            let mut s = sample(draft);
            s.focused = false;
            assert_eq!(composer_integrity(&s, "test"), Ok(()));
            assert_eq!(composer_integrity(&s, "other"), Err(ComposerFault::Changed));
            s.read_only = true;
            s.document = None;
            assert_eq!(composer_integrity(&s, "test"), Err(ComposerFault::ReadOnly));
            s.read_only = false;
            assert_eq!(composer_integrity(&s, "test"), Err(ComposerFault::Inconsistent));
            s.document = Some("different".into());
            assert_eq!(composer_integrity(&s, "test"), Err(ComposerFault::Inconsistent));
        }
    }

    #[test]
    fn setup_readiness_is_read_only_and_refuses_unsafe_state() {
        let mut s = sample("");
        assert_eq!(setup_readiness(&s, "test"), SetupReadiness::Ready);
        s.focused = false;
        assert_eq!(setup_readiness(&s, "test"), SetupReadiness::Wait);
        s.focused = true;
        assert_eq!(setup_readiness(&s, "other"), SetupReadiness::Stop);
        assert_eq!(setup_readiness(&s, ""), SetupReadiness::Stop);
        s.document = None;
        assert_eq!(setup_readiness(&s, "test"), SetupReadiness::Stop);
        assert_eq!(setup_readiness(&sample("existing draft"), "test"), SetupReadiness::Stop);
        let mut s = sample("");
        s.argument_lists.push(ArgumentList { container: "members".into(), visible_items: 1, selected_items: 1 });
        assert_eq!(setup_readiness(&s, "test"), SetupReadiness::Stop);
    }

    #[test]
    fn result_readiness_requires_a_fresh_empty_consistent_composer() {
        let ready = sample("");
        assert_eq!(result_readiness(&ready, "test"), Ok(()));
        let changed = Err("composer changed while awaiting result");
        assert_eq!(result_readiness(&ready, "other"), changed);
        assert_eq!(result_readiness(&sample("user draft"), "test"), changed);
        let mut s = ready.clone();
        s.focused = false;
        assert_eq!(result_readiness(&s, "test"), Err("composer focus lost while awaiting result"));
        let mut s = ready.clone();
        s.read_only = true;
        assert_eq!(result_readiness(&s, "test"), changed);
        let mut s = ready.clone();
        s.document = None;
        assert_eq!(result_readiness(&s, "test"), changed);
        s.document = Some("different".into());
        assert_eq!(result_readiness(&s, "test"), changed);
        let mut s = ready.clone();
        s.suggestions = menu(Command::Collect, true).suggestions;
        assert_eq!(result_readiness(&s, "test"), changed);
        let mut s = ready;
        s.argument_lists.push(ArgumentList { container: "members".into(), visible_items: 1, selected_items: 1 });
        assert_eq!(result_readiness(&s, "test"), changed);
    }

    #[test]
    fn focus_pause_distinguishes_verified_slash_picker_from_interruption() {
        for command in [Command::Collect, Command::Stats, Command::Shop] {
            let mut p = Preparation::with_send_once(command, true);
            let mut initial = sample("");
            initial.focused = false;
            assert!(p.focus_pause_needed(&initial));
            assert_eq!(p.action_result(Action::Type, true), Outcome::Wait);
            let selected = menu(command, true);
            assert!(!p.focus_pause_needed(&selected));
            let mut foreign = selected.clone();
            foreign.suggestions.clear();
            assert!(p.focus_pause_needed(&foreign));
            let mut unverified = selected.clone();
            unverified.suggestions[0].container = None;
            assert!(p.focus_pause_needed(&unverified));
            let mut changed = selected.clone();
            changed.value.push_str(" extra");
            changed.document = Some(changed.value.clone());
            assert!(p.focus_pause_needed(&changed));
            assert_eq!(p.observe(&selected, "test"), Outcome::Act(Action::Accept));
            assert_eq!(p.action_result(Action::Accept, true), Outcome::Wait);
            let mut draft = sample(&format!("{} ",command.text()));
            draft.focused = false;
            assert!(!p.focus_pause_needed(&draft));
            assert_eq!(p.observe(&draft, "test"), Outcome::Wait);
            draft.focused = true;
            assert_eq!(p.observe(&draft, "test"), Outcome::SubmissionReady);
            draft.focused = false;
            assert!(p.focus_pause_needed(&draft));
        }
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
    fn accepted_send(command: Command) -> Preparation {
        let mut p = accepted(command);
        p.send_once = true;
        p
    }

    #[test]
    fn collect_submits_only_once_after_second_snapshot() {
        let mut p = accepted_send(Command::Collect);
        let s = sample("/collect ");
        assert_eq!(p.observe(&s, "test"), Outcome::SubmissionReady);
        assert_eq!(p.observe(&s, "test"), Outcome::Act(Action::Submit));
        assert_eq!(p.action_result(Action::Submit, true), Outcome::SubmitRequested);
        assert_eq!(p.observe(&s, "test"), Outcome::Wait);
        assert_eq!(p.observe(&sample(""), "test"), Outcome::DraftClearedAfterSubmit);
        assert_eq!(p.observe(&s, "test"), Outcome::Inactive);
    }

    #[test]
    fn incomplete_clearance_never_authorizes_another_submit(){
        let mut p=accepted_send(Command::Collect);
        let draft=sample("/collect ");
        assert_eq!(p.observe(&draft,"test"),Outcome::SubmissionReady);
        assert_eq!(p.observe(&draft,"test"),Outcome::Act(Action::Submit));
        assert_eq!(p.action_result(Action::Submit,true),Outcome::SubmitRequested);
        let mut unclear=sample("");
        unclear.argument_lists.push(ArgumentList{container:"fixture".into(),visible_items:1,selected_items:1});
        assert!(matches!(p.observe(&unclear,"test"),Outcome::Stop(_)));
        assert_eq!(p.observe(&sample(""),"test"),Outcome::Inactive);
        assert_eq!(p.observe(&draft,"test"),Outcome::Inactive);
    }
    #[test]
    fn throw_send_requires_observed_picker_and_manual_target() {
        let mut p = accepted_send(Command::Throw);
        let mut s = sample("/throw target:");
        s.focused = false;
        s.argument_lists.push(ArgumentList { container: "members".into(), visible_items: 10, selected_items: 1 });
        assert_eq!(p.observe(&s, "test"), Outcome::TargetRequired);
        assert_eq!(p.observe(&s, "test"), Outcome::Wait);
        let target = sample("/throw target:@Example");
        assert_eq!(p.observe(&target, "test"), Outcome::SubmissionReady);
        assert_eq!(p.observe(&target, "test"), Outcome::Act(Action::Submit));
        p.action_result(Action::Submit, true);
        assert_eq!(p.observe(&sample(""), "test"), Outcome::DraftClearedAfterSubmit);
    }

    #[test]
    fn throw_without_observed_picker_refuses_send() {
        let mut p = accepted_send(Command::Throw);
        p.observe(&sample("/throw target:"), "test");
        assert!(matches!(p.observe(&sample("/throw target:@Example"), "test"), Outcome::Stop(_)));
    }

    #[test]
    fn changed_draft_before_submit_disarms() {
        let mut p = accepted_send(Command::Collect);
        p.observe(&sample("/collect "), "test");
        assert!(matches!(p.observe(&sample("/collect extra"), "test"), Outcome::Stop(_)));
        assert_eq!(p.observe(&sample("/collect "), "test"), Outcome::Inactive);
    }

    #[test]
    fn lost_focus_before_submit_disarms() {
        let mut p = accepted_send(Command::Collect);
        let mut s = sample("/collect ");
        p.observe(&s, "test");
        s.focused = false;
        assert!(matches!(p.observe(&s, "test"), Outcome::Stop(_)));
    }

    #[test]
    fn partial_submission_is_never_retried() {
        let mut p = accepted_send(Command::Collect);
        let s = sample("/collect ");
        p.observe(&s, "test");
        assert_eq!(p.observe(&s, "test"), Outcome::Act(Action::Submit));
        assert!(matches!(p.action_result(Action::Submit, false), Outcome::Stop(_)));
        assert_eq!(p.observe(&s, "test"), Outcome::Inactive);
    }

    #[test]
    fn setup_queries_require_exact_argument_free_draft(){
        for (command,draft) in [(Command::Stats,"/stats "),(Command::Shop,"/upgrade ")] {
            let mut p=accepted_send(command);
            assert_eq!(p.observe(&sample(draft),"test"),Outcome::SubmissionReady);
            assert_eq!(p.observe(&sample(draft),"test"),Outcome::Act(Action::Submit));
            p.action_result(Action::Submit,true);
            assert_eq!(p.observe(&sample(""),"test"),Outcome::DraftClearedAfterSubmit);
        }
        let mut p=accepted_send(Command::Shop);
        assert!(matches!(p.observe(&sample("/upgrade item:"),"test"),Outcome::Stop(_)));
        let mut p=accepted_send(Command::Shop);
        assert_eq!(p.observe(&sample("/upgrade "),"test"),Outcome::SubmissionReady);
        assert!(matches!(p.observe(&sample("/upgrade item:Shovel"),"test"),Outcome::Stop(_)));
    }
    #[test]
    fn default_preparation_cannot_submit() {
        let mut p = accepted(Command::Collect);
        assert_eq!(p.observe(&sample("/collect "), "test"), Outcome::CollectDraftObserved);
        assert_eq!(p.action_result(Action::Submit, true), Outcome::Inactive);
    }
}
