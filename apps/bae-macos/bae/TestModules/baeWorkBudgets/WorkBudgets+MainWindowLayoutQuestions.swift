extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the main
    /// window's own controls, menus and notices, and of the Activity panel and
    /// of closing and switching libraries.
    static let mainWindowLayoutQuestionTotals: [Interaction: Int] = [
        // The menu's panel answers as it opens: its face, content and shadow.
        .notice(.openChoices): 29,
        .notice(.pickChoice): 0,
        .notice(.pressButton): 0,
        .notice(.pressOffButton): 0,
        // The alert's panel of causes answers as the alert opens.
        .notice(.openDetails): 8,
        .notice(.copyAlertDetails): 0,
        .notice(.closeDetails): 0,
        .notice(.retry): 0,
        .notice(.askForDetails): 0,
        .notice(.dismiss): 0,
        .notice(.clickRow): 0,
        .notice(.copyCauses): 0,
        .notice(.copyCausesByScreenReader): 0,
        // Repeats count 247 or 279.
        .showImportSection: 279,
        .showLibrarySection: 443,
        // The person's menu and the Playlists pane, as it opens beside the
        // albums, answer them.
        .openPlaylistsFromPersonMenu: 347,
        .closeAddDeviceFromPersonMenu: 0,
        // The person's menu closes and the invite form's sheet opens.
        .openInviteFromPersonMenu: 446,
        // The main window shows only the person's menu: Settings opens in a
        // window of its own.
        .openSettingsFromPersonMenu: 49,
        .leaveSearchField: 0,
        // The window takes the display's size in one step
        // (`PointerOutsideWindow`), and each part of it lays out again.
        .zoomFromTitleBar: 138,
        .openActivityPanel: 366,
        .openSettingsWithShortcut: 0,
        .openStorageManagerFromViewMenu: 0,
        .syncNowFromFileMenu: 0,
        .copyLibraryIdFromFileMenu: 0,
        .openLibraryFolderFromFileMenu: 0,
        .revealLibraryRefused: 0,
        .cancelLibraryRename: 0,
        .reloadLibrariesOnActivation: 0,
        .openStorageManagerFromActivity: 0,
        .dropFolderOnLibrary: 30,
        .dropFolderOnImport: 0,
        .closeViewMenu: 0,
        // The other library's shell lays out in place of the loading screen.
        // The loading screen and its container each answer seven of these
        // questions. The title bar asks how narrow its search field can get
        // (5 questions), because the field narrows where the window is short
        // of room. The library's heading counts its controls as a view of
        // their own (MacLibraryHeadingControls), which asks 15 of these
        // questions.
        .openALibraryUnderRenameLibrary: 720,
        .activity(.openWithProblems): 203,
        .activity(.dismissProblem): 59,
        .activity(.pressPause): 0,
        .activity(.barStep): 0,
        .activity(.openSyncSettings): 0,
        .activity(.openSubsonicSettings): 0,
        .activity(.openProblem): 8,
        .activity(.lastTransferEnds): 24,
        .saveLibraryRename: 0,
        .playFromSidePauseAfterSave: 0,
        .endSidePauseUnderRenameLibrary: 0,
        // The window lays out its persistent stack as it switches to
        // MacWelcomeLibraries and resizes to fit it. The stack includes the
        // host of the app's cut-off question, an alert of its own that asks
        // nine of these questions. The closing screen and its container each
        // answer seven.
        .closeLibrary: 234,
        // The new window lays out the loading screen once.
        .reopenClosedMainWindow: 68,
        // The other library's shell lays out in place of the first one's,
        // with its one album. The library's heading counts its controls as a
        // view of their own (MacLibraryHeadingControls), which asks 30 of
        // these questions.
        .switchToListedLibrary: 910,
        .scrollMenuToHighlight: 21,
    ]
}
