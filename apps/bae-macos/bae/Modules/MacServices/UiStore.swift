import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Combine
import OSLog
import SwiftUI

private let logger = Logger.bae("UiStore")

// MARK: - Navigation types

public enum MainSection {
    case library
    case importing
}

public enum LibraryBrowserMode: CaseIterable {
    case albums
    case artists
    case composers

    public var displayName: String {
        switch self {
        case .albums: String(localized: "Albums")
        case .artists: String(localized: "Artists")
        case .composers: String(localized: "Composers")
        }
    }
}

/// The tabs of the side pane docked beside the library: the queue, the
/// playlists and the plays.
public enum SidePaneTab: CaseIterable {
    case queue
    case playlists
    case history

    public var title: String {
        switch self {
        case .queue: String(localized: "Queue")
        case .playlists: String(localized: "Playlists")
        case .history: String(localized: "History")
        }
    }
}

/// A page the Library shows in place of what it showed: a person's or a
/// work's.
public enum LibraryPage: Hashable {
    case person(String)
    case work(String)
}

/// A request to show an album in the album grid, by a navigation such as Go
/// to Now Playing rather than a click on its card, and the track in it whose
/// row to show, if any.
public struct AlbumReveal: Equatable, Sendable {
    public let albumId: String
    /// The track whose row the grid scrolls into view and then flashes, or
    /// `nil` for the album alone.
    public let trackId: String?
}

/// The windows that can host the app's shared error alert. The app opens one
/// window of each kind.
public enum ErrorAlertWindow: String {
    case main = "bae.main-window"
    case settings = "bae.settings-window"
    case storageManager = "bae.storage-manager-window"

    public var identifier: NSUserInterfaceItemIdentifier {
        NSUserInterfaceItemIdentifier(rawValue)
    }

    @MainActor
    public static func frontmost() -> Self? {
        // The window getters hand back autoreleased windows, and a caller
        // with no pool of its own would keep them alive for its whole run.
        return autoreleasepool {
            // A sheet or alert can be key. Its window owns the shared error;
            // an alert shows as a sheet on whichever sheet or alert is open.
            var key = NSApp.keyWindow
            while let window = key {
                if let host = host(of: window) { return host }
                key = window.sheetParent ?? window.parent
            }
            return NSApp.orderedWindows.lazy
                .filter { $0.isVisible && !$0.isMiniaturized }
                .compactMap { host(of: $0) }.first
        }
    }

    @MainActor
    private static func host(of window: NSWindow) -> Self? {
        window.identifier.flatMap { Self(rawValue: $0.rawValue) }
    }
}

public struct WindowError: Identifiable {
    public let id = UUID()
    public let error: DisplayError
    /// The alert's title, which says what failed when the window the alert
    /// is in doesn't: "Error" when none.
    public var title: String?
    var window: ErrorAlertWindow?
}

/// The app's error alert: the error it shows, or that waits for a window. It
/// lasts as long as the app, and each library's `UiStore` writes the same one,
/// so a failure that arrives after its library closed still shows.
@Observable
private final class AppErrorAlert: @unchecked Sendable {
    let group = UUID()
    @MainActor
    var error: WindowError?

    nonisolated init() {}
}

// MARK: - UiStore

/// Shared UI-originated state. Views read properties, call methods to mutate.
/// Views never write fields directly. Core never produces this data.
@Observable
public class UiStore: @unchecked Sendable {
    // ── Navigation ─────────────────────────────────────────────────────

    public var activeSection: MainSection = .library
    public var libraryBrowserMode: LibraryBrowserMode = .albums
    /// The New playlist sheet's state while it is open.
    public var newPlaylistSheet: NewPlaylistSheetState?
    public private(set) var selectedAlbumId: String?
    /// The pages the Library shows in place of what it showed, the first one
    /// opened first. The last one fills the Library, and Back closes it. Only
    /// a person's or a work's page opens here.
    public private(set) var libraryPages: [LibraryPage] = []
    /// The tracks picked on the open album's page.
    public let pickedTracks = PickedTracks()
    /// Whether the side pane is docked beside the content.
    public private(set) var showSidePane: Bool = false
    /// The side pane's tab, which it keeps while it is closed.
    public private(set) var sidePaneTab: SidePaneTab = .queue
    /// The playlist open in the side pane's Playlists tab, which the tab
    /// shows again whenever the person comes back to it; `nil` shows the
    /// list of playlists.
    public private(set) var openPlaylistId: String?
    /// Whose plays History shows: a person's member id, or `nil` for
    /// everyone's. History keeps the choice while the pane shows another
    /// tab.
    public private(set) var historyPerson: String?

    /// The requests to show an album in the album grid, which the grid takes
    /// as they come.
    @ObservationIgnored
    public let albumReveals = HeldRequests<AlbumReveal>()
    /// The track whose row flashes, sent once the grid has shown the row a
    /// reveal names, so the flash is seen where the row is.
    public var trackFlashes: AnyPublisher<String, Never> {
        flashes.eraseToAnyPublisher()
    }
    @ObservationIgnored
    private let flashes = PassthroughSubject<String, Never>()

    // ── Shared selections ───────────────────────────────────────────────

    /// Release selected within a given album: one the user picked other than
    /// the album's primary, or the one a navigation named. Missing key means
    /// the primary release.
    public var selectedReleaseIdByAlbum: [String: String] = [:]
    /// The track that the last navigation to an album named, which the
    /// album's page reads ask core to place among the page's rows. A release
    /// the person picks drops it, since core shows the release that holds a
    /// named track.
    public private(set) var navigatedTrackIdByAlbum: [String: String] = [:]

    // ── Import candidate list ───────────────────────────────────────────

    /// The requests to show an import candidate in the candidate list, by
    /// its key, which the list takes as they come.
    @ObservationIgnored
    public let importCandidateReveals = HeldRequests<Data>()

    /// The candidate list sidebar's active tab and filters. UI-originated
    /// session state — surviving a remount so the sidebar doesn't reset to its
    /// defaults on every import-tab switch, and gone at relaunch, where a
    /// filter still hiding rows would read as rows gone missing.
    public var importCandidateTab: BridgeTriageTab = .pending
    public var importCandidateFilterText: String = ""
    public var importCandidatePendingFilter: BridgePendingFilter = .all

    public private(set) var refreshingWatchedFolders: Set<Data> = []

    // ── Find online notices ─────────────────────────────────────────────

    /// Whether the Discogs-not-configured bar has been put away. What it
    /// states is about the app, not any one candidate, so putting it away in
    /// one candidate's pane holds for every pane. Never persisted: a new
    /// launch says it again.
    public private(set) var discogsNoticeDismissed = false

    // ── Overlays ────────────────────────────────────────────────────────

    /// The lightbox over a candidate's folder images or a release's pictures,
    /// while it is open.
    public private(set) var lightbox: PresentedLightbox?
    /// The system sheets open on the window, the first presented at the
    /// bottom. macOS hangs the first from the window and each other from the
    /// sheet before it, which stays open beneath, and dims what each hangs
    /// from: the release editor's Change cover hangs from the editor.
    public private(set) var sheets: [PresentedSheet] = []
    /// The document open in the viewer. It has a layer of its own, over the
    /// sheets: a document opened from the release editor leaves the editor
    /// open beneath it.
    public private(set) var document: OpenDocument?
    /// The read of the document to open, which the next open cancels.
    @ObservationIgnored
    private let documentRead = CancellableTaskSlot()
    public private(set) var isImportFolderPickerPresented = false

    // ── Errors ──────────────────────────────────────────────────────────

    private let alert: AppErrorAlert
    public var errorAlertGroup: UUID { alert.group }
    #if DEBUG
        @MainActor
        // periphery:ignore - read by baeTests
        public var lastError: DisplayError? { alert.error?.error }
    #endif

    // ── Search ─────────────────────────────────────────────────────────

    public var showSearchPopover: Bool = false

    /// Title-bar search popover results. Populated by the title bar's
    /// debounced query task and cleared on dismissal. Lives here because
    /// search is a UI-session concern: the user types into a transient
    /// popover and the result lives only as long as that popover does.
    public var searchResults: SearchResults?

    public nonisolated init() {
        alert = AppErrorAlert()
    }

    /// The store of what follows the library `closed` showed. Both write the
    /// app's one error alert, so a write that still holds `closed` shows its
    /// failure where the person looks.
    public nonisolated init(after closed: UiStore) {
        alert = closed.alert
    }

    // MARK: - Navigation methods

    public func navigateToLibraryRoot() {
        activeSection = .library
    }

    /// Open the New playlist sheet, whose playlist starts with the tracks
    /// `sheet` holds.
    public func presentNewPlaylist(_ sheet: NewPlaylistSheetState) {
        newPlaylistSheet = sheet
    }

    public func setLibraryBrowserMode(_ mode: LibraryBrowserMode) {
        libraryPages = []
        libraryBrowserMode = mode
    }

    public func navigateToAlbum(
        _ albumId: String,
        trackId: String? = nil,
        releaseId: String? = nil
    ) {
        activeSection = .library
        libraryPages = []
        libraryBrowserMode = .albums
        selectedAlbumId = albumId
        if let releaseId {
            selectRelease(releaseId, inAlbum: albumId)
        }
        navigatedTrackIdByAlbum[albumId] = trackId
        albumReveals.send(AlbumReveal(albumId: albumId, trackId: trackId))
    }

    /// Flash `trackId`'s row, once the grid has shown it.
    public func flashTrack(_ trackId: String) {
        flashes.send(trackId)
    }

    public func selectAlbum(_ albumId: String?) {
        selectedAlbumId = albumId
    }

    public func closeAlbumDetail() {
        selectedAlbumId = nil
    }

    public func closeAlbumDetail(ifSelected albumId: String) {
        if selectedAlbumId == albumId { closeAlbumDetail() }
    }

    public func selectRelease(_ releaseId: String, inAlbum albumId: String) {
        selectedReleaseIdByAlbum[albumId] = releaseId
        navigatedTrackIdByAlbum.removeValue(forKey: albumId)
    }

    public func clearSelectedRelease(inAlbum albumId: String) {
        selectedReleaseIdByAlbum.removeValue(forKey: albumId)
        navigatedTrackIdByAlbum.removeValue(forKey: albumId)
    }

    public func switchSection(_ section: MainSection) {
        activeSection = section
    }

    public func setSidePanePresented(_ presented: Bool) {
        showSidePane = presented
    }

    public func toggleSidePane() {
        showSidePane.toggle()
    }

    /// Show the side pane on `tab`.
    public func openSidePane(_ tab: SidePaneTab) {
        sidePaneTab = tab
        showSidePane = true
    }

    public func selectSidePaneTab(_ tab: SidePaneTab) {
        sidePaneTab = tab
    }

    /// Open the playlist `playlistId`'s page in the side pane, on its
    /// Playlists tab.
    public func openPlaylist(_ playlistId: String) {
        openPlaylistId = playlistId
        openSidePane(.playlists)
    }

    /// Show the plays of the person with member id `person` in History, or
    /// everyone's for `nil`.
    public func showHistory(of person: String?) {
        historyPerson = person
    }

    /// Go back from the open playlist to the list of playlists.
    public func closePlaylist() {
        openPlaylistId = nil
    }

    /// Go back to the list of playlists when the open playlist is
    /// `playlistId`, as when the person deletes it.
    public func closePlaylist(_ playlistId: String) {
        if openPlaylistId == playlistId {
            openPlaylistId = nil
        }
    }

    public func setImportCandidateTab(_ tab: BridgeTriageTab) {
        importCandidateTab = tab
    }

    func setImportCandidateFilterText(_ text: String) {
        importCandidateFilterText = text
    }

    func setImportCandidatePendingFilter(_ filter: BridgePendingFilter) {
        importCandidatePendingFilter = filter
    }

    public func setWatchedFolderRefreshing(_ path: Data, _ refreshing: Bool) {
        if refreshing {
            refreshingWatchedFolders.insert(path)
        }
        else {
            refreshingWatchedFolders.remove(path)
        }
    }

    // MARK: - Error methods

    /// Surface a UI-originated error — prose the UI already localized (a failed
    /// drop, a caught Swift error). Core errors crossing the bridge use the
    /// typed overload.
    @MainActor
    public func showError(_ message: String) {
        showError(DisplayError(line: message))
    }

    /// Shows the error in the frontmost window, or in the first window that
    /// opens when none is open, under `title`, which says what failed when
    /// that window doesn't show it.
    @MainActor
    public func showError(_ error: DisplayError, title: String? = nil) {
        alert.error = WindowError(
            error: error,
            title: title,
            window: ErrorAlertWindow.frontmost()
        )
    }

    @MainActor
    public func showError(_ error: DisplayError, in window: ErrorAlertWindow) {
        alert.error = WindowError(error: error, window: window)
    }

    /// Surface a caught error. An error core says has no line — a cancellation —
    /// is dropped rather than raised as an alert with nothing in it.
    @MainActor
    public func showError(_ error: any Error) {
        guard let displayed = DisplayError(error) else { return }
        showError(displayed)
    }

    /// `showError(_:)` under `title`, which says what failed.
    @MainActor
    public func showError(_ error: any Error, title: String) {
        guard let displayed = DisplayError(error) else { return }
        showError(displayed, title: title)
    }

    @MainActor
    public func showError(_ error: any Error, in window: ErrorAlertWindow) {
        guard let displayed = DisplayError(error) else { return }
        showError(displayed, in: window)
    }

    /// `showError(_:title:)` under the title of a failed delete.
    @MainActor
    public func showDeleteFailure(_ error: any Error) {
        showError(error, title: String(localized: "Delete failed"))
    }

    @MainActor
    public func error(in window: ErrorAlertWindow) -> WindowError? {
        guard let shown = alert.error, shown.window == window else {
            return nil
        }
        return shown
    }

    /// An error that arrived with every window closed waits for a window.
    @MainActor
    public func placePendingError() {
        guard var error = alert.error, error.window == nil,
            let window = ErrorAlertWindow.frontmost()
        else { return }
        error.window = window
        alert.error = error
    }

    @MainActor
    public func dismissError(_ id: UUID) {
        guard alert.error?.id == id else { return }
        clearError()
    }

    @MainActor
    func clearError() {
        alert.error = nil
    }

    // MARK: - Overlay methods

    func presentDocument(name: String, text: String) {
        document = OpenDocument(name: name, text: text)
    }

    /// Read the document `name` with `read` and show it in the viewer; a
    /// read that fails shows on the app's alert, naming the file. The read
    /// counts in `commandCount` from now.
    @MainActor
    public func openDocument(
        name: String,
        counting commandCount: UnansweredCount?,
        read: @escaping @Sendable () async throws -> String
    ) {
        documentRead.replace(counting: commandCount) { [self] in
            do {
                let text = try await read()
                try Task.checkCancellation()
                presentDocument(name: name, text: text)
            }
            catch {
                guard !Task.isCancelled else { return }
                // No line means a cancellation, which raises no alert.
                if let failure = DisplayError(error)?
                    .rewording({
                        String(localized: "Could not read \(name): \($0)")
                    })
                {
                    showError(failure)
                }
            }
        }
    }

    public func dismissDocument() {
        document = nil
    }

    @MainActor
    public func presentLightbox(_ lightbox: PresentedLightbox) {
        self.lightbox?.close()
        self.lightbox = lightbox
    }

    @MainActor
    public func closeLightbox() {
        guard let lightbox else {
            logger.debug("No lightbox is open")
            return
        }
        lightbox.close()
        self.lightbox = nil
    }

    public func setImportFolderPickerPresented(_ presented: Bool) {
        isImportFolderPickerPresented = presented
    }

    // MARK: - Find online notice methods

    public func dismissDiscogsNotice() {
        discogsNoticeDismissed = true
    }
}

// MARK: - Sheets

extension UiStore {
    /// Open a system sheet over the ones already open: on the window, or
    /// hung from the top sheet. A sheet that sizes itself to the window the
    /// sheets hang from gives `size`, its size for that window's size. `content`
    /// gets the action that closes this sheet and every sheet hung from it.
    public func presentSheet(
        size: (@Sendable (CGSize) -> CGSize)? = nil,
        @ViewBuilder content: (_ close: @escaping () -> Void) -> some View
    ) {
        let id = UUID()
        let close: () -> Void = { [weak self] in self?.dismissSheet(id) }
        sheets.append(
            PresentedSheet(id: id, size: size, content: AnyView(content(close)))
        )
    }

    /// Close the sheet `id` and every sheet hung from it; a sheet already
    /// closed closes nothing.
    public func dismissSheet(_ id: UUID) {
        guard let level = sheets.firstIndex(where: { $0.id == id }) else {
            // A sheet's close can come after the sheet closed, such as
            // Change cover's after a save, once the editor under it closed.
            logger.debug("Sheet \(id) is closed already; nothing to close")
            return
        }
        dismissSheets(from: level)
    }

    /// Close the sheet at `level` and every sheet hung from it.
    public func dismissSheets(from level: Int) {
        guard level < sheets.count else {
            // SwiftUI reports a sheet it dismissed after the store closed it.
            logger.debug(
                "No sheet is open at level \(level); nothing to close"
            )
            return
        }
        sheets.removeSubrange(level...)
    }

    /// Close every open sheet.
    public func dismissAllSheets() {
        sheets.removeAll()
    }
}

/// A document open in the viewer: the file's name and its text.
public struct OpenDocument: Equatable {
    public let name: String
    public let text: String
}

/// A system sheet: its size for the size of the window the sheets hang from,
/// when it sizes itself to that window, and its content, built once as it
/// opens.
public struct PresentedSheet: Identifiable {
    public let id: UUID
    public let size: (@Sendable (CGSize) -> CGSize)?
    public let content: AnyView
}

// MARK: - Import

extension UiStore {
    public func navigateToImport() {
        activeSection = .importing
    }

    /// Go to the import tab with `candidateKey` selected alone, scrolled to
    /// wherever the list places it.
    public func navigateToImportCandidate(_ candidateKey: Data) {
        activeSection = .importing
        importCandidateReveals.send(candidateKey)
    }

    /// `navigateToImportCandidate(_:)` while Import shows. A command that
    /// selects what it made calls this as it ends, so a person who left
    /// Import stays where they are.
    public func revealImportCandidateIfImporting(_ candidateKey: Data) {
        guard activeSection == .importing else { return }
        navigateToImportCandidate(candidateKey)
    }
}

// MARK: - Library pages

extension UiStore {
    /// Open the page of the person `personId` in the Library, in place of
    /// what it shows. One page shows any credited person.
    public func openPerson(_ personId: String) {
        openLibraryPage(.person(personId))
    }

    /// Open the page of the work `workId` in the Library, in place of what it
    /// shows.
    public func openWork(_ workId: String) {
        openLibraryPage(.work(workId))
    }

    private func openLibraryPage(_ page: LibraryPage) {
        activeSection = .library
        if libraryPages.last != page {
            libraryPages.append(page)
        }
    }

    /// Close `page`, which fills the Library, so that it shows what it showed
    /// before the page opened. A page that no longer fills the Library stays,
    /// and the log says so.
    public func closeLibraryPage(_ page: LibraryPage) {
        guard libraryPages.last == page else {
            logger.error(
                "close of \(String(describing: page)) skipped: it no longer fills the Library"
            )
            return
        }
        libraryPages.removeLast()
    }
}
