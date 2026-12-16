//! Aviso exibido no rodapé. O tom define a cor na interface.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tone {
    Info,
    Success,
    Warning,
    Error,
}

pub(super) struct Status {
    pub(super) tone: Tone,
    pub(super) text: String,
}

impl Status {
    fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
        }
    }

    pub(super) fn success(text: impl Into<String>) -> Self {
        Self::new(Tone::Success, text)
    }

    pub(super) fn warning(text: impl Into<String>) -> Self {
        Self::new(Tone::Warning, text)
    }

    pub(super) fn error(text: impl Into<String>) -> Self {
        Self::new(Tone::Error, text)
    }
}

/// Texto sem tom explícito é apenas informativo.
impl From<&str> for Status {
    fn from(text: &str) -> Self {
        Self::new(Tone::Info, text)
    }
}

impl From<String> for Status {
    fn from(text: String) -> Self {
        Self::new(Tone::Info, text)
    }
}
