#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub name: String,
    pub selected: bool,
    pub container: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgumentList {
    pub container: String,
    pub visible_items: usize,
    pub selected_items: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub composer_name: String,
    pub focused: bool,
    pub read_only: bool,
    pub value: String,
    pub document: Option<String>,
    pub suggestions: Vec<Suggestion>,
    pub argument_lists: Vec<ArgumentList>,
}

// Reasons for refusing a structurally incomplete read. Provider HRESULTs
// remain in the outer Result rather than being recast as missing data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadAbsence {
    MissingComposer,
    AmbiguousComposer,
    ComposerIdentityChanged,
    ListItemTypeChanged,
    DraftChanged,
}
impl ReadAbsence {
    pub fn reason(self) -> &'static str {
        match self {
            Self::MissingComposer => "no unique visible composer",
            Self::AmbiguousComposer => "multiple visible composers",
            Self::ComposerIdentityChanged => "composer identity changed during read",
            Self::ListItemTypeChanged => "list item type changed during read",
            Self::DraftChanged => "draft changed during read",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadObservation<T> {
    Observed(T),
    Unavailable(ReadAbsence),
}
impl<T> ReadObservation<T> {
    // One-shot control guards only need refusal, not the reason.
    pub fn into_option(self) -> Option<T> {
        match self {
            Self::Observed(value) => Some(value),
            Self::Unavailable(_) => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Inconsistent,
    Suggestions,
    UnverifiedSuggestions,
    Empty,
    Text,
    SlashDraft,
    ArgumentLikeDraft,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            Self::Inconsistent => "inconsistent text readings",
            Self::Suggestions => "suggestions visible",
            Self::UnverifiedSuggestions => "suggestions (container unverified)",
            Self::Empty => "empty",
            Self::Text => "text draft",
            Self::SlashDraft => "slash draft (structure unverified)",
            Self::ArgumentLikeDraft => "argument-like draft (structure unverified)",
        }
    }
}

impl Snapshot {
    pub fn state(&self) -> State {
        if self.document.as_ref().is_some_and(|d| d != &self.value) {
            State::Inconsistent
        } else if self.suggestions.iter().any(|c| c.container.is_some()) {
            State::Suggestions
        } else if !self.suggestions.is_empty() {
            State::UnverifiedSuggestions
        } else if self.value.is_empty() {
            State::Empty
        } else if self.value.starts_with('/') {
            // Merely a textual clue, not proof of an actual command or valid arguments.
            if argument_like(&self.value) {
                State::ArgumentLikeDraft
            } else {
                State::SlashDraft
            }
        } else {
            State::Text
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command { Throw, Collect, Stats, Shop }
impl Command {
    pub fn parse(s: &str) -> Option<Self> {
        match s { "throw" => Some(Self::Throw), "collect" => Some(Self::Collect), _ => None }
    }
    pub fn text(self) -> &'static str {
        match self { Self::Throw => "/throw", Self::Collect => "/collect", Self::Stats => "/stats", Self::Shop => "/upgrade" }
    }
    pub fn matches(self, name: &str) -> bool {
        name.split_whitespace().next() == Some(self.text()) && name.ends_with(" Snowball Bot")
    }
    pub fn draft_observed(self, value: &str) -> bool {
        match self { Self::Throw => value == "/throw target:", Self::Collect => value == "/collect ", Self::Stats => value == "/stats ", Self::Shop => value == "/upgrade " }
    }
}

pub fn argument_like(value: &str) -> bool {
    value.starts_with('/') && value.split_once(' ').is_some_and(|(_, rest)| rest.contains(':'))
}

pub fn is_command_label(name: &str) -> bool {
    name.starts_with('/') && name.chars().nth(1).is_some_and(|c| !c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(value: &str) -> Snapshot {
        Snapshot { composer_name: "test".into(), focused: true, read_only: false, value: value.into(),
            document: None, suggestions: Vec::new(), argument_lists: Vec::new() }
    }
    fn suggestion(container: Option<&str>) -> Suggestion {
        Suggestion { name: "/tts message".into(), selected: true,
            container: container.map(str::to_owned) }
    }
    #[test]
    fn structural_read_absence_never_produces_an_observation() {
        let reasons=[ReadAbsence::MissingComposer,ReadAbsence::AmbiguousComposer,
            ReadAbsence::ComposerIdentityChanged,ReadAbsence::ListItemTypeChanged,ReadAbsence::DraftChanged];
        for (i,reason) in reasons.iter().enumerate(){
            assert!(ReadObservation::<Snapshot>::Unavailable(*reason).into_option().is_none());
            assert!(reasons[..i].iter().all(|other|other.reason()!=reason.reason()));
        }
        let s=snapshot("");
        assert_eq!(ReadObservation::Observed(s.clone()).into_option(),Some(s));
    }
    #[test]
    fn distinguishes_empty_and_text() {
        assert_eq!(snapshot("").state(), State::Empty);
        assert_eq!(snapshot("UIA Test").state(), State::Text);
    }
    #[test]
    fn slash_and_argument_like_drafts_are_unverified() {
        assert_eq!(snapshot("/tts").state(), State::SlashDraft);
        assert_eq!(snapshot("/tts message:UIA Test").state(), State::ArgumentLikeDraft);
        assert_eq!(snapshot("/").state(), State::SlashDraft);
    }
    #[test]
    fn suggestions_take_precedence_without_composer_focus() {
        let mut s = snapshot("/tts");
        s.focused = false;
        s.suggestions.push(suggestion(Some("commands")));
        assert_eq!(s.state(), State::Suggestions);
    }
    #[test]
    fn unsupported_container_does_not_hide_suggestions() {
        let mut s = snapshot("/");
        s.suggestions.push(suggestion(None));
        assert_eq!(s.state(), State::UnverifiedSuggestions);
    }
    #[test]
    fn disagreeing_patterns_are_not_trusted() {
        let mut s = snapshot("/tts");
        s.document = Some("/".into());
        s.suggestions.push(suggestion(Some("commands")));
        assert_eq!(s.state(), State::Inconsistent);
    }
    #[test]
    fn matches_exact_command_and_accessible_bot_label() {
        assert!(Command::Throw.matches("/throw target Throw a snowball at someone Snowball Bot"));
        assert!(Command::Collect.matches("/collect Scoop up some snowballs Snowball Bot"));
        assert!(!Command::Throw.matches("/thrower target Snowball Bot"));
        assert!(!Command::Throw.matches("/throw target Another Bot"));
        assert!(!Command::Collect.matches("/throw target Snowball Bot"));
    }
    #[test]
    fn checks_observed_draft_shapes() {
        assert!(Command::Throw.draft_observed("/throw target:"));
        assert!(Command::Collect.draft_observed("/collect "));
        assert!(!Command::Throw.draft_observed("/throw"));
        assert!(!Command::Collect.draft_observed("/collect"));
        assert!(!Command::Throw.draft_observed("/throw target:@someone"));
    }
    #[test]
    fn setup_commands_are_not_public_plan_commands(){
        assert_eq!(Command::parse("stats"),None);
        assert_eq!(Command::parse("upgrade"),None);
        assert!(Command::Stats.draft_observed("/stats "));
        assert!(Command::Shop.draft_observed("/upgrade "));
        assert!(!Command::Shop.draft_observed("/upgrade item:"));
        assert!(!Command::Shop.draft_observed("/upgrade item:Shovel"));
        assert!(Command::Shop.matches("/upgrade View shop Snowball Bot"));
        assert!(!Command::Shop.matches("/upgrade View shop Other Bot"));
    }
    #[test]
    fn recognizes_argument_shape_only() {
        assert!(argument_like("/tts message:"));
        assert!(!argument_like("/tts"));
        assert!(!argument_like("text: draft"));
    }
    #[test]
    fn filters_command_labels() {
        assert!(is_command_label("/tts message"));
        assert!(!is_command_label("/"));
        assert!(!is_command_label("/ invalid"));
        assert!(!is_command_label("ordinary text"));
    }
}
