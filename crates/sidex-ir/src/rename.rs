//! Conversion of names between naming conventions.
//!
//! [`RenameFunction`] represents a conversion chosen in a schema. Generators
//! that always use the same convention call the respective function, for example
//! [`to_snake_case`], directly.

use std::str::FromStr;

use thiserror::Error;

/// A conversion of a name to a naming convention.
///
/// The [`FromStr`] implementation accepts the convention spelled in itself, for
/// example `camelCase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameFunction {
    /// `none`: Keeps the name.
    None,
    /// `lowercase`: Lowercases the name without separating its words.
    Lowercase,
    /// `UPPERCASE`: Uppercases the name without separating its words.
    Uppercase,
    /// `camelCase`
    CamelCase,
    /// `PascalCase`
    PascalCase,
    /// `snake_case`
    SnakeCase,
    /// `SCREAMING_SNAKE_CASE`
    ScreamingSnakeCase,
    /// `kebab-case`
    KebabCase,
    /// `SCREAMING-KEBAB-CASE`
    ScreamingKebabCase,
}

/// The name of a [`RenameFunction`] is unknown.
#[derive(Debug, Error)]
#[error(
    "Unknown rename function `{0}`. Expected `none`, `lowercase`, `UPPERCASE`, \
     `camelCase`, `PascalCase`, `snake_case`, `SCREAMING_SNAKE_CASE`, \
     `kebab-case`, or `SCREAMING-KEBAB-CASE`."
)]
pub struct InvalidRenameFunctionError(String);

impl RenameFunction {
    /// Converts the *input* string.
    pub fn apply_to(&self, input: &str) -> String {
        match self {
            RenameFunction::None => input.to_owned(),
            RenameFunction::Lowercase => input.to_lowercase(),
            RenameFunction::Uppercase => input.to_uppercase(),
            RenameFunction::CamelCase => to_camel_case(input),
            RenameFunction::PascalCase => to_pascal_case(input),
            RenameFunction::SnakeCase => to_snake_case(input),
            RenameFunction::ScreamingSnakeCase => to_screaming_snake_case(input),
            RenameFunction::KebabCase => to_kebab_case(input),
            RenameFunction::ScreamingKebabCase => to_screaming_kebab_case(input),
        }
    }
}

impl FromStr for RenameFunction {
    type Err = InvalidRenameFunctionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "none" => Ok(Self::None),
            "lowercase" => Ok(Self::Lowercase),
            "UPPERCASE" => Ok(Self::Uppercase),
            "camelCase" => Ok(Self::CamelCase),
            "PascalCase" => Ok(Self::PascalCase),
            "snake_case" => Ok(Self::SnakeCase),
            "SCREAMING_SNAKE_CASE" => Ok(Self::ScreamingSnakeCase),
            "kebab-case" => Ok(Self::KebabCase),
            "SCREAMING-KEBAB-CASE" => Ok(Self::ScreamingKebabCase),
            _ => Err(InvalidRenameFunctionError(s.to_owned())),
        }
    }
}

/// Converts the *input* string to `PascalCase`.
pub fn to_pascal_case(input: &str) -> String {
    to_mixed_case(input, true)
}

/// Converts the *input* string to `camelCase`.
pub fn to_camel_case(input: &str) -> String {
    to_mixed_case(input, false)
}

/// Converts the *input* string to `snake_case`.
pub fn to_snake_case(input: &str) -> String {
    to_separated_case(input, '_', false)
}

/// Converts the *input* string to `SCREAMING_SNAKE_CASE`.
pub fn to_screaming_snake_case(input: &str) -> String {
    to_separated_case(input, '_', true)
}

/// Converts the *input* string to `kebab-case`.
pub fn to_kebab_case(input: &str) -> String {
    to_separated_case(input, '-', false)
}

/// Converts the *input* string to `SCREAMING-KEBAB-CASE`.
pub fn to_screaming_kebab_case(input: &str) -> String {
    to_separated_case(input, '-', true)
}

/// Converts the *input* string to words distinguished by their first letter.
fn to_mixed_case(input: &str, capitalize_first: bool) -> String {
    let mut result = String::with_capacity(input.len());
    let mut capitalize = capitalize_first;
    for (c, split) in iter_chars_boundary(input) {
        if c.is_alphanumeric() {
            if capitalize || split {
                result.extend(c.to_uppercase());
                capitalize = false;
            } else {
                result.extend(c.to_lowercase());
            }
        }
    }
    result
}

/// Converts the *input* string to words joined by `separator`.
fn to_separated_case(input: &str, separator: char, uppercase: bool) -> String {
    let mut result = String::with_capacity(2 * input.len());
    for (c, split) in iter_chars_boundary(input) {
        if split {
            result.push(separator);
        }
        if c.is_alphanumeric() {
            if uppercase {
                result.extend(c.to_uppercase());
            } else {
                result.extend(c.to_lowercase());
            }
        }
    }
    result
}

/// Iterates over the characters of `input`, each with a flag indicating whether
/// it starts a new word.
///
/// Words start at a change between digits, letters, and separators, and at an
/// uppercase letter after a lowercase letter. The first word has no flag, unless it
/// follows a separator as in `_id`.
fn iter_chars_boundary(input: &str) -> impl '_ + Iterator<Item = (char, bool)> {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum State {
        Initial,
        Number,
        Lowercase,
        Uppercase,
        Separator,
    }

    let mut state = State::Initial;
    input.chars().map(move |c| {
        let (next, boundary) = if c.is_alphabetic() {
            if c.is_lowercase() {
                (
                    State::Lowercase,
                    !matches!(state, State::Lowercase | State::Uppercase | State::Initial),
                )
            } else {
                (
                    State::Uppercase,
                    !matches!(state, State::Uppercase | State::Initial),
                )
            }
        } else if c.is_numeric() {
            (
                State::Number,
                !matches!(state, State::Number | State::Initial),
            )
        } else {
            (State::Separator, false)
        };
        state = next;
        (c, boundary)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Leading separators start a word, on which existing JSON names depend.
    #[test]
    fn leading_separators() {
        assert_eq!(to_camel_case("_id"), "Id");
        assert_eq!(to_snake_case("_id"), "_id");
    }

    /// Every convention can be converted to every other one.
    #[test]
    fn converts_between_conventions() {
        for test_case in [
            [
                "TestInput",
                "testInput",
                "test_input",
                "TEST_INPUT",
                "test-input",
                "TEST-INPUT",
            ],
            [
                "Test3Abc",
                "test3Abc",
                "test_3_abc",
                "TEST_3_ABC",
                "test-3-abc",
                "TEST-3-ABC",
            ],
            [
                "Test423Abc",
                "test423Abc",
                "test_423_abc",
                "TEST_423_ABC",
                "test-423-abc",
                "TEST-423-ABC",
            ],
        ] {
            for input in test_case {
                assert_eq!(to_pascal_case(input), test_case[0]);
                assert_eq!(to_camel_case(input), test_case[1]);
                assert_eq!(to_snake_case(input), test_case[2]);
                assert_eq!(to_screaming_snake_case(input), test_case[3]);
                assert_eq!(to_kebab_case(input), test_case[4]);
                assert_eq!(to_screaming_kebab_case(input), test_case[5]);
            }
        }
    }
}
