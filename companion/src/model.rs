#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub name: String,
    pub selected: bool,
    pub container: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub focused: bool,
    pub read_only: bool,
    pub value: String,
    pub document: Option<String>,
    pub suggestions: Vec<Suggestion>,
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
            if self.value.split_once(' ').is_some_and(|(_, rest)| rest.contains(':')) {
                State::ArgumentLikeDraft
            } else {
                State::SlashDraft
            }
        } else {
            State::Text
        }
    }
}

pub fn is_command_label(name: &str) -> bool {
    name.starts_with('/') && name.chars().nth(1).is_some_and(|c| !c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(value: &str) -> Snapshot {
        Snapshot { focused: true, read_only: false, value: value.into(),
            document: None, suggestions: Vec::new() }
    }
    fn suggestion(container: Option<&str>) -> Suggestion {
        Suggestion { name: "/tts message".into(), selected: true,
            container: container.map(str::to_owned) }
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
    fn filters_command_labels() {
        assert!(is_command_label("/tts message"));
        assert!(!is_command_label("/"));
        assert!(!is_command_label("/ invalid"));
        assert!(!is_command_label("ordinary text"));
    }
}
