extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of History.
    static let historyLayoutQuestionTotals: [Interaction: Int] = [
        // 6 of them go to the day reader around History's plays.
        .selectHistoryTab: 185,
        // Repeats count up to 520; the window's own part varies by 12.
        .openHistory: 520,
        .showHistoryOfPerson: 211,
        // The two day headings' words change, so SwiftUI measures them again.
        .changeDayInHistory: 10,
        .openAlbumFromHistoryByDoubleClick: 0,
        .openAlbumFromHistoryMenu: 65,
        .playFromHistoryMenu: 256,
        .playPickedFromHistoryMenu: 39,
        .retryFailedHistory: 248,
        .chooseHistoryPersonWhileReading: 29,
        .showSecondChosenHistory: 74,
        // The add badge's count shows on the queue button: the window lays
        // out its title bar once, and the button and its hover style each
        // answer one alignment question, and the menu's panel asks 65 more.
        // Repeats count 85, and CI's runs on main counted the window's part
        // up to 2 more.
        .playNextFromHistoryMenu: 87,
        // As for Play next: repeats count 85, and CI's runs on main counted
        // the window's part up to 2 more.
        .addToQueueFromHistoryMenu: 87,
    ]
}
