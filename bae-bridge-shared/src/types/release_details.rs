/// The page a name opens. Declares `bae_types::credits::PersonPageLink`.
pub type BridgePersonLink = bae_types::credits::PersonPageLink;

#[uniffi::remote(Enum)]
pub enum BridgePersonLink {
    /// The page of the artist with this id.
    Artist { id: String },
    /// The page of the composer with this id.
    Composer { id: String },
}
