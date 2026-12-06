//! The stars a person rates an album or a track with.

/// One to five stars. A document writes them as the number, 1 to 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "i64", into = "i64")]
pub enum Stars {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
}

impl From<Stars> for i64 {
    fn from(stars: Stars) -> Self {
        stars as i64
    }
}

impl TryFrom<i64> for Stars {
    type Error = String;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        Self::from_stored(value).ok_or_else(|| format!("{value} is not a number of stars"))
    }
}

impl Stars {
    /// Returns the stars for a stored value from 1 to 5, or `None` for any
    /// other value.
    pub fn from_stored(value: i64) -> Option<Self> {
        match value {
            1 => Some(Self::One),
            2 => Some(Self::Two),
            3 => Some(Self::Three),
            4 => Some(Self::Four),
            5 => Some(Self::Five),
            _ => None,
        }
    }
}
