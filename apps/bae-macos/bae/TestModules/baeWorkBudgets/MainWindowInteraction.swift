/// What the person does with the main window, its title bar and menus, and
/// the open library.
enum MainWindowInteraction: Hashable, Sendable {
    /// A launch of the app, already open with its window closed, shows a new
    /// window.
    case reopenClosedMainWindow
    /// File ▸ Open Library opens another library in place of the open one.
    case switchToListedLibrary
    /// Close Library returns to the welcome chooser.
    case closeLibrary
    /// Escape closes Rename Library.
    case cancelLibraryRename
    /// Another library opens in place of the one Rename Library names.
    case openALibraryUnderRenameLibrary
    /// Rename saves the library's name, which closes the sheet and reads the
    /// libraries again.
    case saveLibraryRename
    /// Play on the side pause card, after a save closed the sheet that was
    /// over it, plays the next side.
    case playFromSidePauseAfterSave
    /// The pause between sides ends under Rename Library, and its card goes.
    case endSidePauseUnderRenameLibrary
    /// Up Arrow scrolls the highlighted item of a tall menu into view.
    case scrollMenuToHighlight
    /// Reveal Library in Finder in the File menu, when Finder shows no
    /// folder, opens an alert.
    case revealLibraryRefused
    /// A click on the title bar's Import or Library tab shows that section.
    case showImportSection, showLibrarySection
    /// Playlists in the person's menu opens the list of playlists.
    case openPlaylistsFromPersonMenu
    /// Done on Add a device, opened from the person's menu, closes the sheet,
    /// which ends the pairing.
    case closeAddDeviceFromPersonMenu
    /// Invite someone… in the person's menu opens the invite.
    case openInviteFromPersonMenu
    /// Settings… in the person's menu opens Settings.
    case openSettingsFromPersonMenu
    /// Escape in the search field takes the keys out of it.
    case leaveSearchField
    /// A double click on an empty part of the title bar zooms the window.
    case zoomFromTitleBar
    /// A click on the title bar's Activity button opens the Activity panel.
    case openActivityPanel
    /// The Settings shortcut opens the Settings window.
    case openSettingsWithShortcut
    /// Storage Manager in the View menu opens its window.
    case openStorageManagerFromViewMenu
    /// Sync Now in the File menu asks core to sync.
    case syncNowFromFileMenu
    /// Copy Library ID in the File menu copies the open library's ID.
    case copyLibraryIdFromFileMenu
    /// Reveal Library in Finder in the File menu opens the library's folder.
    case openLibraryFolderFromFileMenu
    /// The app comes to the front and reads the libraries again, for File ▸
    /// Open Library.
    case reloadLibrariesOnActivation
    /// Open storage manager in the Activity panel opens its window.
    case openStorageManagerFromActivity
    /// A folder dropped on the Library goes to Import.
    case dropFolderOnLibrary
    /// A folder dropped on Import is added there.
    case dropFolderOnImport
    /// Escape closes the menu of the view's name.
    case closeViewMenu
}
