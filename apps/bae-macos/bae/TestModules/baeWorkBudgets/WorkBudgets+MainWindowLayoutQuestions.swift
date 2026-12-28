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
        .mainWindow(.showImportSection): 279,
        .mainWindow(.showLibrarySection): 443,
        // The person's menu and the Playlists pane, as it opens beside the
        // albums, answer them.
        .mainWindow(.openPlaylistsFromPersonMenu): 347,
        .mainWindow(.closeAddDeviceFromPersonMenu): 0,
        // The person's menu closes and the invite form's sheet opens.
        .mainWindow(.openInviteFromPersonMenu): 446,
        // The main window shows only the person's menu: Settings opens in a
        // window of its own.
        .mainWindow(.openSettingsFromPersonMenu): 49,
        .mainWindow(.leaveSearchField): 0,
        // The window takes the display's size in one step
        // (`PointerOutsideWindow`), and each part of it lays out again.
        .mainWindow(.zoomFromTitleBar): 138,
        .mainWindow(.openActivityPanel): 366,
        .mainWindow(.openSettingsWithShortcut): 0,
        .mainWindow(.openStorageManagerFromViewMenu): 0,
        .mainWindow(.syncNowFromFileMenu): 0,
        .mainWindow(.copyLibraryIdFromFileMenu): 0,
        .mainWindow(.openLibraryFolderFromFileMenu): 0,
        .mainWindow(.revealLibraryRefused): 0,
        .mainWindow(.cancelLibraryRename): 0,
        .mainWindow(.reloadLibrariesOnActivation): 0,
        .mainWindow(.openStorageManagerFromActivity): 0,
        .mainWindow(.dropFolderOnLibrary): 30,
        .mainWindow(.dropFolderOnImport): 0,
        .mainWindow(.closeViewMenu): 0,
        // The other library's shell lays out in place of the loading screen.
        // The loading screen and its container each answer seven of these
        // questions. The title bar asks how narrow its search field can get
        // (5 questions), because the field narrows where the window is short
        // of room. The library's heading counts its controls as a view of
        // their own (MacLibraryHeadingControls), which asks 15 of these
        // questions.
        .mainWindow(.openALibraryUnderRenameLibrary): 720,
        .activity(.openWithProblems): 203,
        .activity(.dismissProblem): 59,
        .activity(.pressPause): 0,
        .activity(.barStep): 0,
        .activity(.openSyncSettings): 0,
        .activity(.openSubsonicSettings): 0,
        .activity(.openProblem): 8,
        .activity(.lastTransferEnds): 24,
        .activity(.metadataStartsWaiting): 5,
        .mainWindow(.saveLibraryRename): 0,
        .mainWindow(.playFromSidePauseAfterSave): 0,
        .mainWindow(.endSidePauseUnderRenameLibrary): 0,
        // The window lays out its persistent stack as it switches to
        // MacWelcomeLibraries and resizes to fit it. The stack includes the
        // host of the app's cut-off question, an alert of its own that asks
        // nine of these questions. The closing screen and its container each
        // answer seven.
        .mainWindow(.closeLibrary): 234,
        // The new window lays out the loading screen once.
        .mainWindow(.reopenClosedMainWindow): 68,
        // The other library's shell lays out in place of the first one's,
        // with its one album. The library's heading counts its controls as a
        // view of their own (MacLibraryHeadingControls), which asks 30 of
        // these questions.
        .mainWindow(.switchToListedLibrary): 910,
        .mainWindow(.scrollMenuToHighlight): 21,
    ]
}
