/// What the person does in the identifier band, and an answer that reaches it.
enum IdentifierBandInteraction: Hashable, Sendable {
    /// A press on a barcode's chip leaves the barcode out.
    case leaveOutBarcode
    /// A press on "+N more" lists the catalog numbers nothing confirmed.
    case listCatalogNumbers
    /// A press on a listed catalog number chooses it.
    case chooseCatalogNumber
    /// A press on a chip's "+N" lists every ISRC.
    case listIsrcs
    /// A press on a failed chip's Retry asks its lookups again.
    case retryLookups
    /// Leaving a title field whose words did not change.
    case leaveUnchangedTitle
    /// Leaving a title field whose words changed searches by them.
    case leaveChangedTitle
    /// Leaving a cleared title field searches with no title.
    case leaveClearedTitle
    /// Core's answer to the ISRCs' lookup reaches their chip.
    case takeIsrcAnswer
}
