/// What the person does in Settings' Library pane.
enum LibraryPaneInteraction: Hashable, Sendable {
    /// A click on Rename… in Settings' Library pane opens the Rename library
    /// sheet.
    case openRenameLibrary
    /// A click on Rename in the Rename library sheet renames the library.
    case renameLibrary
    /// A click on Rename in the Rename library sheet that core refuses.
    case refuseRenameLibrary
    /// A click on Cancel in the Rename library sheet while the name saves.
    case cancelRenameWhileSaving
    /// Show in Finder in Settings' Library pane.
    case showLibraryFolder
    /// Dismiss on a finished change under the library's name takes it off the
    /// Library pane, or says why core refused.
    case dismissLibraryAdminChange, refuseDismissLibraryAdminChange
    /// A click on Set up a cloud home… in Settings' Library pane opens the
    /// setup sheet.
    case openCloudHomeSetup
    /// Heart in the Albums or Tracks pop-up of Settings' Library pane makes
    /// the library rate albums or tracks with hearts.
    case chooseAlbumRatingSystem, chooseTrackRatingSystem
}
