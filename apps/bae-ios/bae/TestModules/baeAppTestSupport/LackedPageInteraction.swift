/// An interaction with the pages of an album and of a work that the library
/// lacks, which one interaction test performs.
enum LackedPageInteraction: Hashable {
    /// Tapping an album that the library lacks on a person’s page opens its
    /// page.
    case openAlbum
    /// Back on a lacked album’s page returns to the person’s page.
    case goBackFromAlbum
    /// Tapping a work that the library lacks on a person’s page opens its
    /// page.
    case openWork
    /// Back on a lacked work’s page returns to the person’s page.
    case goBackFromWork
    /// View in library on a lacked album’s page opens the album.
    case openHeldAlbum
    /// Tapping a writer on a lacked work’s page opens their page.
    case openWriter
    /// Tapping a part that the library lacks, on a lacked work’s page, opens
    /// its page.
    case openLackedPart
    /// Tapping a part that the library holds, on a lacked work’s page, opens
    /// the work.
    case openHeldPart
    /// View in library on a lacked work’s page opens the work.
    case openHeldWork
    /// Tapping a work that the library holds, in a lacked album’s credits,
    /// opens it.
    case openHeldWorkFromAlbum
    /// Tapping a work that the library lacks, in a lacked album’s credits,
    /// opens its page.
    case openLackedWorkFromAlbum
    /// Tapping a work that the library lacks, in a held album’s details, opens
    /// its page.
    case openLackedWorkFromHeldAlbum
}
