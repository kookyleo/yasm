/// Validate that every `(state, input)` transition pair is unique.
///
/// This is evaluated at compile time by [`define_state_machine!`].
#[doc(hidden)]
pub const fn __assert_unique_transitions(transitions: &[(&str, &str)]) {
    let mut current = 0;

    while current < transitions.len() {
        let mut candidate = current + 1;

        while candidate < transitions.len() {
            if __const_str_eq(transitions[current].0, transitions[candidate].0)
                && __const_str_eq(transitions[current].1, transitions[candidate].1)
            {
                panic!("duplicate state/input transition");
            }

            candidate += 1;
        }

        current += 1;
    }
}

const fn __const_str_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();

    if left.len() != right.len() {
        return false;
    }

    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }

    true
}

/// Internal helper macro - generates common parts of state machine
#[macro_export]
#[doc(hidden)] // Hide internal macro
macro_rules! __define_state_machine_common {
    (
        $name:ident,
        { $($state:ident),* },
        { $($input:ident),* },
        $initial:ident,
        { $( $from:ident + $inp:ident => $to:ident ),* }
    ) => {
        const _: () = {
            $crate::macros::__assert_unique_transitions(&[
                $((stringify!($from), stringify!($inp))),*
            ]);
        };

        /// State enumeration type
        #[derive(Debug, Clone, Hash, PartialEq, Eq)]
        pub enum State {
            $($state),*
        }

        /// Input enumeration type
        #[derive(Debug, Clone, Hash, PartialEq, Eq)]
        pub enum Input {
            $($input),*
        }

        impl std::fmt::Display for State {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(State::$state => write!(f, stringify!($state)),)*
                }
            }
        }

        impl std::str::FromStr for State {
            type Err = $crate::ParseValueError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $(stringify!($state) => Ok(State::$state),)*
                    _ => Err($crate::ParseValueError::new(
                        "state",
                        s,
                        &[$(stringify!($state)),*],
                    )),
                }
            }
        }

        impl std::fmt::Display for Input {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(Input::$input => write!(f, stringify!($input)),)*
                }
            }
        }

        impl std::str::FromStr for Input {
            type Err = $crate::ParseValueError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $(stringify!($input) => Ok(Input::$input),)*
                    _ => Err($crate::ParseValueError::new(
                        "input",
                        s,
                        &[$(stringify!($input)),*],
                    )),
                }
            }
        }

        /// State machine struct
        pub struct $name;

        impl $crate::StateMachine for $name {
            type State = State;
            type Input = Input;

            fn states() -> Vec<Self::State> {
                vec![$(State::$state),*]
            }

            fn inputs() -> Vec<Self::Input> {
                vec![$(Input::$input),*]
            }

            fn initial_state() -> Self::State {
                State::$initial
            }

            fn state_name(state: &Self::State) -> String {
                format!("{:?}", state)
            }

            fn input_name(input: &Self::Input) -> String {
                format!("{:?}", input)
            }

            fn valid_inputs(state: &Self::State) -> Vec<Self::Input> {
                let mut inputs = Vec::new();
                $(
                    if matches!(state, State::$from) {
                        inputs.push(Input::$inp);
                    }
                )*
                inputs
            }

            /// Deterministic state transition implementation
            fn next_state(state: &Self::State, input: &Self::Input) -> Option<Self::State> {
                #[allow(unreachable_patterns)]
                match (state, input) {
                    $(
                        (State::$from, Input::$inp) => Some(State::$to),
                    )*
                    _ => None,
                }
            }
        }
    };
}

/// Serde support helper macro
#[macro_export]
#[doc(hidden)]
macro_rules! __define_state_machine_serde {
    ({ $($state:ident),* }, { $($input:ident),* }) => {
        impl serde::Serialize for State {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                match self {
                    $(State::$state => serializer.serialize_str(stringify!($state)),)*
                }
            }
        }

        impl<'de> serde::Deserialize<'de> for State {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let s = String::deserialize(deserializer)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }

        impl serde::Serialize for Input {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                match self {
                    $(Input::$input => serializer.serialize_str(stringify!($input)),)*
                }
            }
        }

        impl<'de> serde::Deserialize<'de> for Input {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let s = String::deserialize(deserializer)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

/// Macro for defining deterministic state machines - serde-enabled version
///
/// This macro is used to quickly define deterministic state machines where each state+input
/// combination can have at most one next state.
///
/// # Syntax
/// ```rust
/// use yasm::define_state_machine;
/// define_state_machine! {
///     name: MyStateMachine,
///     states: { State1, State2, State3 },
///     inputs: { Input1, Input2 },
///     initial: State1,
///     transitions: {
///         State1 + Input1 => State2,
///         State2 + Input2 => State3,
///     }
/// }
/// ```
///
/// # Parameters
/// - `name`: Name of the state machine struct
/// - `states`: List of all possible states
/// - `inputs`: List of all possible inputs
/// - `initial`: Initial state
/// - `transitions`: State transition rules in the format `from_state + input => to_state`
///
/// Duplicate state/input pairs are rejected at compile time:
///
/// ```compile_fail
/// use yasm::define_state_machine;
///
/// define_state_machine! {
///     name: InvalidMachine,
///     states: { Draft, Review, Approved },
///     inputs: { Submit },
///     initial: Draft,
///     transitions: {
///         Draft + Submit => Review,
///         Draft + Submit => Approved
///     }
/// }
/// ```
#[cfg(feature = "serde")]
#[macro_export]
macro_rules! define_state_machine {
    (
        name: $name:ident,
        states: { $($state:ident),* $(,)? },
        inputs: { $($input:ident),* $(,)? },
        initial: $initial:ident,
        transitions: {
            $(
                $from:ident + $inp:ident => $to:ident
            ),* $(,)?
        }
    ) => {
        // Call common part
        $crate::__define_state_machine_common!(
            $name,
            { $($state),* },
            { $($input),* },
            $initial,
            { $( $from + $inp => $to ),* }
        );

        // Add serde support
        $crate::__define_state_machine_serde!(
            { $($state),* },
            { $($input),* }
        );
    };
}

/// Macro for defining deterministic state machines - non-serde version
///
/// This macro is used to quickly define deterministic state machines where each state+input
/// combination can have at most one next state.
///
/// # Syntax
/// ```rust
/// use yasm::define_state_machine;
/// define_state_machine! {
///     name: MyStateMachine,
///     states: { State1, State2, State3 },
///     inputs: { Input1, Input2 },
///     initial: State1,
///     transitions: {
///         State1 + Input1 => State2,
///         State2 + Input2 => State3,
///     }
/// }
/// ```
///
/// # Parameters
/// - `name`: Name of the state machine struct
/// - `states`: List of all possible states
/// - `inputs`: List of all possible inputs
/// - `initial`: Initial state
/// - `transitions`: State transition rules in the format `from_state + input => to_state`
///
/// Duplicate state/input pairs are rejected at compile time:
///
/// ```compile_fail
/// use yasm::define_state_machine;
///
/// define_state_machine! {
///     name: InvalidMachine,
///     states: { Draft, Review, Approved },
///     inputs: { Submit },
///     initial: Draft,
///     transitions: {
///         Draft + Submit => Review,
///         Draft + Submit => Approved
///     }
/// }
/// ```
#[cfg(not(feature = "serde"))]
#[macro_export]
macro_rules! define_state_machine {
    (
        name: $name:ident,
        states: { $($state:ident),* $(,)? },
        inputs: { $($input:ident),* $(,)? },
        initial: $initial:ident,
        transitions: {
            $(
                $from:ident + $inp:ident => $to:ident
            ),* $(,)?
        }
    ) => {
        // Call common part
        $crate::__define_state_machine_common!(
            $name,
            { $($state),* },
            { $($input),* },
            $initial,
            { $( $from + $inp => $to ),* }
        );
    };
}
