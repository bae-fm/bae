use super::BridgeFactTerm;

/// What a list of an album's releases calls one of them, worded. Declares
/// `bae_views::album_detail::WordedReleaseName`.
pub type BridgeReleaseName = bae_views::album_detail::WordedReleaseName;

#[uniffi::remote(Enum)]
pub enum BridgeReleaseName {
    /// The name the person gave it.
    Named { name: String },
    /// No name: its year and media, whichever it states. The media arrive
    /// worded, and the surface joins them after the year.
    Described { year: Option<i32>, media: Vec<BridgeFactTerm> },
    /// No name and nothing to describe it by: its place among the album's
    /// releases, counted from one, worded with `core.release.numbered`.
    Numbered { number: i64 },
}
