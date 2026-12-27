/// What the person does in the History pane, and what reaches it.
enum HistoryInteraction: Hashable, Sendable {
    /// A click on History in the person's menu opens the side pane on its History tab.
    case openHistory
    /// A person's name in the History pane's choice shows that person's plays.
    case showHistoryOfPerson
    /// The calendar day changes while the History pane shows.
    case changeDayInHistory
    /// A double click on a play's row in History opens the track's album at the track.
    case openAlbumFromHistoryByDoubleClick
    /// Go to album in a History play's menu opens the track's album.
    case openAlbumFromHistoryMenu
    /// Play in a History play's menu plays the track's release from the track.
    case playFromHistoryMenu
    /// Play next in a History play's menu puts the track at the front of Up next.
    case playNextFromHistoryMenu
    /// Add to queue in a History play's menu puts the track at the end of Up next.
    case addToQueueFromHistoryMenu
    /// Play in the menu of History's picked plays plays their tracks.
    case playPickedFromHistoryMenu
    /// Press Retry where History says its first read failed.
    case retryFailedHistory
    /// Choose whose plays History shows while its reads wait.
    case chooseHistoryPersonWhileReading
    /// The reads of the second choice of whose plays History shows answer.
    case showSecondChosenHistory
    /// Select History in the side pane.
    case selectHistoryTab
}
