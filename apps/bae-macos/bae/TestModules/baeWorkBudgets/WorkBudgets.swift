import BaeKitViews
import WorkBudgetTable

/// An interaction the person has with the app, which one interaction test
/// performs. A new interaction goes into its area's enum.
enum Interaction: Hashable, Sendable {
    case settings(SettingsInteraction)
    case albumDetail(AlbumDetailInteraction)
    case queueAndPlaylists(QueueAndPlaylistsInteraction)
    case libraryGrid(LibraryGridInteraction)
    case welcome(WelcomeInteraction)
    case playback(PlaybackInteraction)
    case search(SearchInteraction)
    case mainWindow(MainWindowInteraction)
    case personAndWorkPages(PersonAndWorkPagesInteraction)
    case history(HistoryInteraction)
    case personSheet(PersonSheetInteraction)
    case picture(PictureInteraction)
    /// What the person does with the formats of Save as, in Settings' list
    /// and in the format editor.
    case saveFormat(SaveFormatInteraction)
    case importList(ImportListInteraction)
    case identifierBand(IdentifierBandInteraction)
    case searchForm(SearchFormInteraction)
    case importPane(ImportPaneInteraction)
    case importBulk(ImportBulkInteraction)
    case previewOverlay(PreviewOverlayInteraction)
    case importSettings(ImportSettingsInteraction)
    case releaseEditor(ReleaseEditorInteraction)
    case castPicker(CastPickerInteraction)
    case syncPage(SyncPageInteraction)
    case peoplePage(PeoplePageInteraction)
    case storageAction(StorageActionInteraction)
    case details(DetailsInteraction)
    case leaving(LeavingInteraction)
    case storageManager(StorageManagerInteraction)
    case welcomeCode(WelcomeCodeInteraction)
    case welcomeRecovery(WelcomeRecoveryInteraction)
    case cloudHomeSetup(CloudHomeSetupInteraction)
    case lateDelete(LateDeleteInteraction)
    case notice(NoticeInteraction)
    case restoreCode(RestoreCodeInteraction)
    case sidePause(SidePauseInteraction)
    case activity(ActivityInteraction)
    case addLibrary(AddLibraryInteraction)
    case lightbox(LightboxInteraction)
    case coverSheet(CoverSheetInteraction)
    case appLifecycle(AppLifecycleInteraction)
    case libraryOpening(LibraryOpeningInteraction)
    case libraryBrowse(LibraryBrowseInteraction)
    case libraryPane(LibraryPaneInteraction)
    case personPictures(PersonPicturesInteraction)
    case personEditor(PersonEditorInteraction)
    case personPage(PersonPageInteraction)
}

/// The Mac app's budgets of SwiftUI work (`WorkBudgetTable`). A view type has a
/// budget for its body runs and its placements. It has none for size and
/// alignment questions: SwiftUI asks a view as many as the stacks around it are
/// deep, whatever the view holds, so each interaction limits them in one total
/// (`layoutQuestions`).
enum WorkBudgets: WorkBudgetTableWithTurns {
    typealias BudgetedInteraction = Interaction
}
