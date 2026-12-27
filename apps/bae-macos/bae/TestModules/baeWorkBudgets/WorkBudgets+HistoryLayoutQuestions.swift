extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of History.
    static let historyLayoutQuestionTotals: [Interaction: Int] = [
        // 6 of them go to the day reader around History's plays.
        .history(.selectHistoryTab): 185,
        // Repeats count up to 520; the window's own part varies by 12.
        .history(.openHistory): 520,
        .history(.showHistoryOfPerson): 211,
        // The two day headings' words change, so SwiftUI measures them again.
        .history(.changeDayInHistory): 10,
        .history(.openAlbumFromHistoryByDoubleClick): 0,
        .history(.openAlbumFromHistoryMenu): 65,
        .history(.playFromHistoryMenu): 256,
        .history(.playPickedFromHistoryMenu): 39,
        .history(.retryFailedHistory): 248,
        .history(.chooseHistoryPersonWhileReading): 29,
        .history(.showSecondChosenHistory): 74,
        // The add badge's count shows on the queue button: the window lays
        // out its title bar once, and the button and its hover style each
        // answer one alignment question, and the menu's panel asks 65 more.
        // Repeats count 85, and CI's runs on main counted the window's part
        // up to 2 more.
        .history(.playNextFromHistoryMenu): 87,
        // As for Play next: repeats count 85, and CI's runs on main counted
        // the window's part up to 2 more.
        .history(.addToQueueFromHistoryMenu): 87,
    ]
}
