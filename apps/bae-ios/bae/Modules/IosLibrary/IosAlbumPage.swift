import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosAlbumPage")

/// The track an album's page opens at, and the release it is on.
public struct AlbumTrackFocus: Hashable {
    let releaseId: String
    let trackId: String

    public init(
        releaseId: String,
        trackId: String
    ) {
        self.releaseId = releaseId
        self.trackId = trackId
    }
}

/// An album's page: the release the person picked, else the release of the
/// track it opens at, else the primary release, read live, with the album's
/// More menu in the bar, and the sheets a track's menu opens over it.
public struct IosAlbumPage: View {
    @CountsBody(IosAlbumPage.self)
    private var countsBody

    let albumId: String
    let back: Text
    /// The track the page scrolls to, when a track opened it.
    let focus: AlbumTrackFocus?

    @Environment(Library.self)
    private var library
    /// The release the page shows; nil shows the primary.
    @State
    private var chosenReleaseId: String?
    /// The page's four reads, which show the album and the chosen release in
    /// place, made as the page first draws.
    @State
    private var reader = DetailReaderBox<AlbumPageReader>()

    public init(albumId: String, back: Text, focus: AlbumTrackFocus? = nil) {
        self.albumId = albumId
        self.back = back
        self.focus = focus
        _chosenReleaseId = State(initialValue: focus?.releaseId)
    }

    private var request: BridgeAlbumDetailRequest {
        BridgeAlbumDetailRequest(
            albumId: albumId,
            chosenReleaseId: chosenReleaseId,
            trackId: nil
        )
    }

    public var body: some View {
        // A view that is always there carries the reads: SwiftUI runs no task
        // on the empty view a page draws while it reads.
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            TrackMenuHost { opener in
                AlbumScreen(
                    albumId: albumId,
                    back: back,
                    reader: reader.reader { AlbumPageReader(library: library) },
                    focus: focus,
                    opener: opener,
                    onPickRelease: { chosenReleaseId = $0 }
                )
            }
        }
        // Another release moves the open reads in place, so only the page
        // leaving closes them.
        .readTaskOnAppearance(id: request) { show() }
        // A cover stops the reads and keeps the page, which the reads update
        // again when the cover closes.
        .onCovered {
            reader.reader { AlbumPageReader(library: library) }.suspend()
        }
        .task {
            await Task.untilCancelled()
            reader.reader { AlbumPageReader(library: library) }.close()
        }
        .countsLayout(countsBody)
    }

    private func show() {
        reader.reader { AlbumPageReader(library: library) }.show(request)
    }
}

/// The album page with its bar: the album's More menu once the album is
/// read, and what the menu asks and shows over the page. Once the album has
/// left the library, the page says so and has no menu. Delete album… asks
/// first; a delete that succeeds closes the page, and one that fails keeps
/// it open with the error under the bar. Unpin asks first while the
/// device's setting says to. The shown release's storage is a read of its
/// own, which the page's transfer lines and the menu's Pin or Unpin follow.
private struct AlbumScreen: View {
    @CountsBody(AlbumScreen.self)
    private var countsBody

    let albumId: String
    let back: Text
    let reader: AlbumPageReader
    let focus: AlbumTrackFocus?
    let opener: TrackMenuOpener
    let onPickRelease: (String) -> Void

    @Environment(Library.self)
    private var library
    @Environment(Downloads.self)
    private var downloads
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(SessionMessages.self)
    private var messages
    @Environment(StorageReads.self)
    private var storageReads
    @Environment(\.commandCount)
    private var commandCount
    // The page closes through the path, so this view reads no dismiss action,
    // which every push and pop changes.
    @Environment(\.closeDeletedPage)
    private var closeDeletedPage
    @Environment(\.libraryHome)
    private var home
    /// A heart the person chose, shown until its write returns. The menu
    /// and the page's head read it, so a choice redraws only them.
    @State
    private var pendingHeart = PendingHeart()
    @State
    private var asksToDelete = false
    /// Why the last delete failed, under the bar until the next try.
    @State
    private var deleteFailure: DisplayError?
    /// The release the Unpin question is about, while it shows.
    @State
    private var unpinAsked: String?
    /// Whether an unpin runs, which only the menu reads.
    @State
    private var pendingUnpin = PendingUnpin()
    /// The shown release's storage as its read last answered.
    @State
    private var storage = DetailReadState<BridgeReleaseStorageBand>.reading
    @State
    private var storageReader: KeyedDetailReader<BridgeReleaseStorageBand, String>?
    /// How far the page has scrolled, which only the bar's title reads.
    @State
    private var scroll = IosPageScroll()

    /// What the reads have answered, or why one failed.
    private var state: DetailReadState<AlbumPageValue> {
        DetailReadState(reader.state)
    }

    var body: some View {
        IosDetailScreen(back: back, subject: barSubject) {
            if case .read(let detail) = state {
                IosAlbumMenu(
                    detail: detail,
                    rating: detail.head.rating,
                    pendingHeart: pendingHeart,
                    storage: storage.value,
                    pendingUnpin: pendingUnpin,
                    actions: menuActions(detail)
                )
                // On the More button, so the question's popover points at
                // what the person tapped.
                .confirmation(
                    IosConfirmation(
                        Text("Delete this album?"),
                        message: Text(verbatim: deletionLine),
                        confirm: Text("Delete"),
                        isPresented: $asksToDelete,
                        onConfirm: delete
                    )
                )
            }
        } content: {
            switch state {
            case .reading:
                EmptyView()
            case .missing:
                IosContentUnavailable(Text("This album is not in your library anymore."))
                    .iosFillsScreen()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load this album"),
                    error: error,
                    retry: { reader.retry() }
                )
            case .read(let detail):
                IosAlbumPageContent(
                    detail: detail,
                    pendingHeart: pendingHeart,
                    storage: storage,
                    scroll: scroll,
                    retryStorage: { storageReader?.retry() },
                    onPickRelease: onPickRelease,
                    focus: focus?.trackId,
                    opener: opener
                ) {
                    deleteFailureNotice
                }
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        .detailReading(
            id: state.value?.release.id,
            open: storageReads.releaseStorageBand,
            state: $storage,
            reader: $storageReader
        )
        // The last release's storage offers nothing for the next one. An album
        // that leaves the library has no next one, so nothing is reset then.
        .onChange(of: state.value?.release.id) { _, releaseId in
            guard releaseId != nil else { return }
            if case .reading = storage { return }
            storage = .reading
        }
        .overlay {
            if let releaseId = unpinAsked {
                unpinAlert(releaseId)
            }
        }
        .countsLayout(countsBody)
    }

    /// What deleting the album deletes and keeps.
    private var deletionLine: String {
        home == .cloud
            ? String(
                localized:
                    "bae will permanently delete every release of this album from your devices and the cloud, and keep the original files in your folders."
            )
            : KeptLibraryWords.albumDeletion
    }

    /// What unpinning a release removes and keeps.
    private var unpinLine: String {
        if case .computer(let name) = home {
            return String(
                localized:
                    "bae will remove its files from this iPhone now. The release stays on \(name) and plays from there while it answers."
            )
        }
        return String(
            localized:
                "bae will remove its files from this iPhone now. The release stays in the cloud and streams while you are online."
        )
    }

    /// Asks before the release's files leave this iPhone.
    private func unpinAlert(_ releaseId: String) -> some View {
        IosAlert(
            String(localized: "Unpin this release?"),
            message: unpinLine,
            isPresented: Binding(
                get: { unpinAsked != nil },
                set: { if !$0 { unpinAsked = nil } }
            ),
            buttons: [
                IosAlertButton(String(localized: "Unpin"), preferred: true) {
                    unpin(releaseId, after: .unpin(dontShowAgain: false))
                },
                IosAlertButton(String(localized: "Unpin, do not ask again")) {
                    unpin(releaseId, after: .unpin(dontShowAgain: true))
                },
                IosAlertButton(String(localized: "Cancel")),
            ]
        )
    }

    /// The notice under the bar when the last delete failed.
    @ViewBuilder
    private var deleteFailureNotice: some View {
        if let deleteFailure {
            IosNotice(
                Text("Album not deleted"),
                subtitle: home == .cloud
                    ? Text("Its releases are still on your devices and in the cloud.")
                    : Text("Its releases are still on your devices."),
                tone: .danger,
                primary: IosNoticeButton(label: Text("Retry"), action: delete),
                secondary: IosNoticeButton(label: Text("Details")) {
                    messages.show(deleteFailure)
                }
            )
            .padding(.top, ThemeSpace.related)
            .padding(.horizontal, ThemeSpace.edge)
        }
    }

    /// The album in the bar, once the page has read it.
    private var barSubject: IosBarSubject? {
        guard case .read(let detail) = state else { return nil }
        return IosBarSubject(
            name: detail.head.album.title,
            picture: .cover(detail.release.cover.map(ImageContent.libraryImage)),
            scroll: scroll
        )
    }

    private func menuActions(_ detail: AlbumPageValue) -> AlbumMenuActions {
        let library = library
        let downloads = downloads
        let releaseId = detail.release.id
        let target = BridgeRatingTarget.album(id: albumId)
        return AlbumMenuActions(
            rate: { stars in
                messages.perform("rate album \(albumId)") {
                    try await library.albumWrites.setRating(target, stars)
                }
            },
            heart: { hearted in
                pendingHeart.choose(hearted, counting: library.unanswered) {
                    hearted in
                    do {
                        try await library.albumWrites.setHearted(target, hearted)
                    }
                    catch {
                        if let failure = logger.failure("heart album failed", error) {
                            messages.show(failure)
                        }
                    }
                }
            },
            pin: {
                messages.perform("pin release \(releaseId)") {
                    try await downloads.queuePins([releaseId])
                }
            },
            unpin: {
                if UnpinAsk.asks(askBeforeUnpinning: configStore.config.askBeforeUnpinning) {
                    unpinAsked = releaseId
                }
                else {
                    run(UnpinAsk.withoutAsking, unpinning: releaseId)
                }
            },
            setPrimary: {
                messages.perform("set primary release \(releaseId)") {
                    try await library.albumWrites.setPrimaryRelease(albumId, releaseId)
                }
            },
            delete: { asksToDelete = true }
        )
    }

    private func unpin(_ releaseId: String, after answer: UnpinAsk.Answer) {
        run(UnpinAsk.steps(after: answer), unpinning: releaseId)
    }

    /// Send an Unpin's `steps` for `releaseId`. A failed setting write
    /// leaves the release pinned and shows why, as a failed unpin does.
    private func run(_ steps: [UnpinAsk.Step], unpinning releaseId: String) {
        let downloads = downloads
        pendingUnpin.run(counting: commandCount) {
            do {
                try await UnpinAsk.run(
                    steps,
                    stopAsking: { try await downloads.setAskBeforeUnpinning(false) },
                    unpin: { try await downloads.unpinReleases([releaseId]) }
                )
            }
            catch {
                if let failure = logger.failure("unpin release \(releaseId) failed", error) {
                    messages.show(failure)
                }
            }
        }
    }

    /// Delete the album; the page closes once the delete succeeds, and a
    /// failure keeps it open with why under the bar.
    private func delete() {
        let deleteAlbum = library.albumWrites.deleteAlbum
        let reader = reader
        let albumId = albumId
        let closeDeletedPage = closeDeletedPage
        if deleteFailure != nil {
            deleteFailure = nil
        }
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await reader.delete({
                    try await deleteAlbum(albumId)
                    return true
                }) {
                    closeDeletedPage { $0.isPage(ofAlbum: albumId) }
                }
            }
            catch {
                deleteFailure = logger.failure("delete album \(albumId) failed", error)
            }
        }
    }
}

extension PendingHeart {
    /// `rating` as the album shows it: the heart the person chose in place of
    /// the read's, until its write returns.
    func shown(_ rating: BridgeAlbumRating) -> BridgeAlbumRating {
        guard case .heart(_, let hearters) = rating, let choice else { return rating }
        return .heart(hearted: choice, hearters: hearters)
    }
}
