use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

/// Error returned when a generated state or input cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseValueError {
    kind: &'static str,
    value: String,
    expected: &'static [&'static str],
}

impl ParseValueError {
    /// Create a parse error for a generated state-machine value.
    pub fn new(
        kind: &'static str,
        value: impl Into<String>,
        expected: &'static [&'static str],
    ) -> Self {
        Self {
            kind,
            value: value.into(),
            expected,
        }
    }

    /// Return the kind of value that failed to parse, such as `state` or `input`.
    pub fn kind(&self) -> &'static str {
        self.kind
    }

    /// Return the invalid string value.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Return all accepted string values.
    pub fn expected(&self) -> &'static [&'static str] {
        self.expected
    }
}

impl Display for ParseValueError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "invalid {} {:?}; expected one of: {}",
            self.kind,
            self.value,
            self.expected.join(", ")
        )
    }
}

impl Error for ParseValueError {}

/// A structured error returned when a state transition cannot be performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionError<S, I> {
    /// The input is not valid for the current state.
    InvalidInput { state: S, input: I },
    /// The state-machine definition reported the input as valid but provided no transition.
    NoTransition { state: S, input: I },
}

impl<S: Debug, I: Debug> Display for TransitionError<S, I> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput { state, input } => {
                write!(f, "invalid input {input:?} for state {state:?}")
            }
            Self::NoTransition { state, input } => {
                write!(
                    f,
                    "no transition defined from state {state:?} with input {input:?}"
                )
            }
        }
    }
}

impl<S: Debug, I: Debug> Error for TransitionError<S, I> {}
