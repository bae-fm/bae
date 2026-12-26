use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use serde::{Deserialize, Serialize};

/// One piece of a name pattern: a value the save fills in, or text the person
/// typed, kept as typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NamePiece<Value> {
    Value(Value),
    Text(String),
}

/// The characters typed text may not hold: the ones a name can't have on
/// every volume a save writes to.
const FORBIDDEN: [char; 9] = ['\\', ':', '?', '*', '"', '<', '>', '|', '/'];

/// Why a pattern can't make a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NamePatternError {
    /// The pattern has no pieces.
    #[error("the pattern is empty")]
    Empty,
    /// The first piece is typed text starting with `.`, which would hide the
    /// file.
    #[error("the pattern starts with a dot")]
    StartsWithDot,
    /// Typed text holds this character.
    #[error("the pattern holds {0:?}, which a name can't have")]
    ForbiddenCharacter(char),
}

impl TypedError for NamePatternError {
    fn record(&self, fields: &mut ErrorFields) {
        fields
            .kind(error_kind!(self, NamePatternError { Empty, StartsWithDot, ForbiddenCharacter }));
        match self {
            Self::Empty | Self::StartsWithDot | Self::ForbiddenCharacter(_) => {}
        }
    }
}

impl NamePatternError {
    /// The columns a pattern's stored verdict is: the kind, and the character
    /// of a forbidden one.
    pub(crate) fn stored(self) -> (&'static str, Option<String>) {
        match self {
            Self::Empty => ("empty", None),
            Self::StartsWithDot => ("starts_with_dot", None),
            Self::ForbiddenCharacter(character) => {
                ("forbidden_character", Some(character.to_string()))
            }
        }
    }

    /// The verdict that the `*_pattern_error` and `*_pattern_character`
    /// columns hold; none when the pattern can make a name.
    pub(super) fn from_stored(
        kind: Option<&str>,
        character: Option<&str>,
    ) -> Result<Option<Self>, bae_store::DbError> {
        let unreadable = || {
            bae_store::DbError::unreadable(
                "a name pattern's verdict",
                format!("{kind:?} with {character:?}"),
            )
        };
        Ok(match (kind, character) {
            (None, None) => None,
            (Some("empty"), None) => Some(Self::Empty),
            (Some("starts_with_dot"), None) => Some(Self::StartsWithDot),
            (Some("forbidden_character"), Some(character)) => {
                let mut characters = character.chars();
                match (characters.next(), characters.next()) {
                    (Some(character), None) => Some(Self::ForbiddenCharacter(character)),
                    _ => return Err(unreadable()),
                }
            }
            _ => return Err(unreadable()),
        })
    }
}

/// A name pattern: pieces in order, each a value or typed text. A save fills
/// each value and keeps the text as typed (see [`Self::fill`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamePattern<Value>(Vec<NamePiece<Value>>);

impl<Value> NamePattern<Value> {
    pub fn new(pieces: Vec<NamePiece<Value>>) -> Self {
        Self(pieces)
    }

    pub fn pieces(&self) -> &[NamePiece<Value>] {
        &self.0
    }

    /// Whether the pattern can make a name, and if not, why.
    pub fn validate(&self) -> Result<(), NamePatternError> {
        if self.0.is_empty() {
            return Err(NamePatternError::Empty);
        }
        for (index, piece) in self.0.iter().enumerate() {
            let NamePiece::Text(text) = piece else { continue };
            if index == 0 && text.starts_with('.') {
                return Err(NamePatternError::StartsWithDot);
            }
            if let Some(character) = text.chars().find(|character| FORBIDDEN.contains(character)) {
                return Err(NamePatternError::ForbiddenCharacter(character));
            }
        }
        Ok(())
    }

    /// Whether some piece is typed text of nothing, which a pattern never
    /// stores: typing nothing adds no piece.
    pub fn has_empty_text(&self) -> bool {
        self.0.iter().any(|piece| matches!(piece, NamePiece::Text(text) if text.is_empty()))
    }

    /// The pattern's text with `value_of` filled in for each value: no
    /// spaces added between pieces, none collapsed, and a value that is
    /// empty leaves only its neighbours' text.
    pub fn fill(&self, value_of: impl Fn(&Value) -> String) -> String {
        self.fill_parts(value_of, str::to_owned).collect()
    }

    pub(super) fn fill_parts<'a, Part>(
        &'a self,
        value_of: impl Fn(&Value) -> Part + 'a,
        text_of: impl Fn(&str) -> Part + 'a,
    ) -> impl Iterator<Item = Part> + 'a {
        self.0.iter().map(move |piece| match piece {
            NamePiece::Value(value) => value_of(value),
            NamePiece::Text(text) => text_of(text),
        })
    }
}

#[cfg(test)]
#[path = "name_pattern_tests.rs"]
mod tests;
