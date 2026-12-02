#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub name: String,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub focused: bool,
    pub read_only: bool,
    pub value: String,
    pub document: Option<String>,
    pub suggestions: Vec<Suggestion>,
}

impl Snapshot {
    // These are observations, not proof that a command is ready to submit.
    pub fn state(&self) -> &'static str {
        if !self.suggestions.is_empty() {
            "suggestions visible"
        } else if self.value.is_empty() {
            "empty"
        } else if self.value.starts_with('/') {
            "slash draft (structure unverified)"
        } else {
            "text draft"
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
        Snapshot {
            focused: true,
            read_only: false,
            value: value.into(),
            document: None,
            suggestions: Vec::new(),
        }
    }
    #[test]
    fn distinguishes_empty_and_text() {
        assert_eq!(snapshot("").state(), "empty");
        assert_eq!(snapshot("UIA Test").state(), "text draft");
    }
    #[test]
    fn does_not_claim_slash_draft_is_ready() {
        assert_eq!(snapshot("/tts message:UIA Test").state(),
                   "slash draft (structure unverified)");
    }
    #[test]
    fn suggestions_take_precedence() {
        let mut s = snapshot("/tts");
        s.suggestions.push(Suggestion { name: "/tts message".into(), selected: true });
        assert_eq!(s.state(), "suggestions visible");
    }
    #[test]
    fn filters_command_labels() {
        assert!(is_command_label("/tts message"));
        assert!(!is_command_label("/"));
        assert!(!is_command_label("/ invalid"));
        assert!(!is_command_label("ordinary text"));
    }
}
