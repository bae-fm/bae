/// An interaction with History, which one interaction test performs.
enum HistoryInteraction: Hashable {
    /// Choosing History in the person's menu opens History, which lists the
    /// library's plays under their days.
    case open
    /// Choosing History in the person's menu opens History of a library with
    /// no plays, which says so.
    case openEmpty
    /// Choosing a person in History's menu of whose plays lists that person's
    /// plays alone.
    case showAPersonsPlays
    /// Choosing a person in History's menu while History is scrolled lists
    /// that person's plays from the first one.
    case showAPersonsPlaysWhenScrolled
    /// Choosing a person with no plays in History's menu says there are no
    /// plays from them.
    case showAPersonWithNoPlays
    /// A tap on a play in History opens the play's album.
    case openPlayedAlbum
    /// Back on a play's album returns to History where the person left it,
    /// with the plays that arrived meanwhile.
    case backFromPlayedAlbum
    /// The calendar day changes while History shows.
    case changeDay
    /// A play arrives above the rows on screen of a scrolled History.
    case playArrivesAbove
    /// A play arrives while History is at its top, which shows it.
    case playArrivesAtTop
}
