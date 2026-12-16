import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("AlbumPageContainer")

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
public struct AlbumPageContainer: View {
    @CountsBody(AlbumPageContainer.self)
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
    private var reader = AlbumPageReaderBox()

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
                    reader: reader.reader(for: library),
                    focus: focus,
                    opener: opener,
                    onPickRelease: { chosenReleaseId = $0 }
                )
            }
        }
        // Another release moves the open reads in place, so only the page
        // leaving closes them.
        .readTask(id: request) { show() }
        .task {
            await Task.untilCancelled()
            reader.reader(for: library).close()
        }
        .countsLayout(countsBody)
    }

    private func show() {
        reader.reader(for: library).show(request)
    }
}

/// The reader of an album page, made when the page first needs it. Making
/// it changes no state, so the page draws no more for it.
private final class AlbumPageReaderBox {
    private var made: AlbumPageReader?

    @MainActor
    func reader(for library: Library) -> AlbumPageReader {
        if let made { return made }
        let reader = AlbumPageReader(library: library)
        made = reader
        return reader
    }
}

/// The album page with its bar: the album's More menu once the album is
/// read, and what the menu asks and shows over the page. Delete album… asks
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
    @Environment(\.dismiss)
    private var dismiss
    /// A heart the person chose, shown until its write returns.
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
    /// Whether an unpin runs, which takes Unpin from the menu.
    @State
    private var unpinning = false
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
        let read = reader.state
        if let value = read.value { return .read(value) }
        if let error = read.error { return .failed(error) }
        return read.delivered ? .missing : .reading
    }

    var body: some View {
        IosDetailScreen(back: back, subject: barSubject) {
            if case .read(let detail) = state {
                AlbumOptionsMenu(
                    detail: detail,
                    rating: shownRating(detail.head.rating),
                    storage: storage.value,
                    unpinning: unpinning,
                    actions: menuActions(detail)
                )
            }
        } content: {
            switch state {
            case .reading, .missing:
                EmptyView()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load this album"),
                    error: error,
                    retry: { reader.retry() }
                )
            case .read(let detail):
                AlbumPage(
                    detail: detail,
                    rating: shownRating(detail.head.rating),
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
        // The last release's storage offers nothing for the next one.
        .onChange(of: state.value?.release.id) {
            if case .reading = storage { return }
            storage = .reading
        }
        .confirmationDialog(
            Text("Delete this album?"),
            isPresented: $asksToDelete,
            titleVisibility: .visible
        ) {
            Button("Delete", role: .destructive, action: delete)
        } message: {
            Text(
                "bae will permanently delete every release of this album from your devices and the cloud, and keep the original files in your folders."
            )
        }
        .alert(
            Text("Unpin this release?"),
            isPresented: Binding(
                get: { unpinAsked != nil },
                set: { if !$0 { unpinAsked = nil } }
            ),
            presenting: unpinAsked
        ) { releaseId in
            Button("Unpin") { unpin(releaseId, after: .unpin(dontShowAgain: false)) }
                .keyboardShortcut(.defaultAction)
            Button("Unpin, do not ask again") {
                unpin(releaseId, after: .unpin(dontShowAgain: true))
            }
            Button("Cancel", role: .cancel) {}
        } message: { _ in
            Text(
                "bae will remove its files from this iPhone now. The release stays in the cloud and streams while you are online."
            )
        }
        .countsLayout(countsBody)
    }

    /// The notice under the bar when the last delete failed.
    @ViewBuilder
    private var deleteFailureNotice: some View {
        if let deleteFailure {
            IosNotice(
                Text("Album not deleted"),
                subtitle: Text("Its releases are still on your devices and in the cloud."),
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

    /// The album's rating, with a heart the person chose in place of the
    /// read's until its write returns.
    private func shownRating(_ rating: BridgeAlbumRating) -> BridgeAlbumRating {
        guard case .heart(_, let hearters) = rating, let chosen = pendingHeart.choice
        else { return rating }
        return .heart(hearted: chosen, hearters: hearters)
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
                pendingHeart.choose(hearted) { hearted in
                    do {
                        try await library.albumWrites.setHearted(target, hearted)
                    }
                    catch {
                        logger.error("heart album failed: \(String(reflecting: error))")
                        messages.show(error)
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
        unpinning = true
        Task {
            defer { unpinning = false }
            do {
                try await UnpinAsk.run(
                    steps,
                    stopAsking: { try await downloads.setAskBeforeUnpinning(false) },
                    unpin: { try await downloads.unpinReleases([releaseId]) }
                )
            }
            catch {
                logger.error("unpin release \(releaseId) failed: \(String(reflecting: error))")
                messages.show(error)
            }
        }
    }

    /// Delete the album; the page closes once the delete succeeds, and a
    /// failure keeps it open with why under the bar.
    private func delete() {
        let library = library
        let albumId = albumId
        if deleteFailure != nil {
            deleteFailure = nil
        }
        Task {
            do {
                try await library.albumWrites.deleteAlbum(albumId)
                dismiss()
            }
            catch {
                logger.error("delete album \(albumId) failed: \(String(reflecting: error))")
                deleteFailure = DisplayError(error)
            }
        }
    }
}
