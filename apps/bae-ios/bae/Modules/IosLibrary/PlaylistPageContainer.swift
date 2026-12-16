import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("PlaylistPageContainer")

/// A playlist's page and its two live reads.
public struct PlaylistPageContainer: View {
    @CountsBody(PlaylistPageContainer.self)
    private var countsBody

    let playlistId: String
    let back: Text

    @Environment(Library.self)
    private var library
    @State
    private var head = PlaylistPageHead()
    @State
    private var entries = PlaylistEntryList()
    @State
    private var headReader: KeyedDetailReader<BridgePlaylistHead, String>?

    public init(playlistId: String, back: Text) {
        self.playlistId = playlistId
        self.back = back
    }

    public var body: some View {
        let head = head
        let entries = entries
        PlaylistScreen(
            playlistId: playlistId,
            back: back,
            head: head,
            entries: entries,
            retryHead: { headReader?.retry() }
        )
        .detailReading(
            id: playlistId,
            open: library.playlistReads.playlistHead,
            state: Binding(get: { head.answer }, set: head.receive),
            reader: $headReader
        )
        .detailReading(
            id: playlistId,
            open: library.playlistReads.playlistEntries,
            state: Binding(get: { entries.answer }, set: entries.receive),
            reader: Binding(get: { entries.reader }, set: { entries.reader = $0 })
        )
        .countsLayout(countsBody)
    }
}

/// The playlist's bar and list. The bar reads the playlist's head, and the
/// list reads the entries and their order.
private struct PlaylistScreen: View {
    @CountsBody(PlaylistScreen.self)
    private var countsBody

    let playlistId: String
    let back: Text
    let head: PlaylistPageHead
    let entries: PlaylistEntryList
    let retryHead: () -> Void

    @Environment(Library.self)
    private var library
    @Environment(Playback.self)
    private var playback
    @State
    private var scroll = IosPageScroll()
    @State
    private var options = PlaylistOptions()

    var body: some View {
        IosScreen(back: back) { dismiss in
            let navigation = head.navigation
            return (barSubject(navigation), menu(navigation, dismiss: dismiss))
        } content: {
            TrackMenuHost { opener in
                GeometryReader { screen in
                    page(opener)
                        .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            }
            .safeAreaInset(edge: .bottom, spacing: 0) {
                IosNowPlayingBarContainer().iosMiniPlayerPlacement()
            }
        }
        .environmentSheet(
            readingPresentation: {
                @Bindable
                var options = options
                return $options.editing
            }
        ) {
            if let summary = head.answer.value?.summary {
                let writes = library.playlistWrites
                PlaylistSheet(
                    title: Text("Edit playlist"),
                    name: summary.card.name,
                    sharing: summary.card.sharing,
                    mode: .edit
                ) { name, sharing in
                    try await writes.edit(playlistId, name, sharing)
                }
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func page(_ opener: TrackMenuOpener) -> some View {
        switch head.status {
        case .reading:
            EmptyView()
        case .missing:
            ScrollView {
                IosContentUnavailable(
                    Text("This playlist is not in your library anymore.")
                )
                .iosFillsScreen()
            }
        case .failed(let error):
            failure(error, retry: retryHead)
        case .available:
            switch entries.status {
            case .reading, .missing:
                EmptyView()
            case .failed(let error):
                failure(error, retry: { entries.reader?.retry() })
            case .available:
                PlaylistEntries(
                    playlistId: playlistId,
                    yours: head.yours,
                    entries: entries,
                    opener: opener,
                    head: head,
                    options: options,
                    scroll: scroll
                )
                .equatable()
            }
        }
    }

    private func failure(_ error: DisplayError, retry: @escaping () -> Void) -> some View {
        ScrollView {
            DetailReadFailure(
                title: Text("Could not load this playlist"),
                error: error,
                retry: retry
            )
        }
    }

    private func barSubject(_ navigation: PlaylistPageHead.Navigation?) -> IosBarSubject? {
        guard let navigation else { return nil }
        let picture: IosLibraryRowArt =
            switch navigation.cover {
            case .single(nil): .none
            case .single, .grid: .playlist(navigation.cover)
            }
        return IosBarSubject(name: navigation.name, picture: picture, scroll: scroll)
    }

    @ViewBuilder
    private func menu(_ navigation: PlaylistPageHead.Navigation?, dismiss: DismissAction)
        -> some View
    {
        if let navigation {
            @Bindable
            var options = options
            IosMoreMenu(label: Text("Playlist options")) {
                Button("Shuffle") { playback.playPlaylist(playlistId, nil, true) }
                if navigation.yours {
                    Button("Edit playlist…") { options.editing = true }
                    Button("Delete playlist…", role: .destructive) { options.asksToDelete = true }
                }
            }
            .confirmationDialog(
                Text("Delete \(navigation.name)?"),
                isPresented: $options.asksToDelete,
                titleVisibility: .visible
            ) {
                Button("Delete", role: .destructive) {
                    options.delete(playlistId, writes: library.playlistWrites, dismiss: dismiss)
                }
            } message: {
                Text(
                    "bae will delete this playlist from every device. Its tracks stay in the library."
                )
            }
        }
    }
}

enum PlaylistReadStatus: Equatable {
    case reading
    case missing
    case failed(DisplayError)
    case available

    init(_ read: DetailReadState<some Sendable>) {
        switch read {
        case .reading: self = .reading
        case .missing: self = .missing
        case .failed(let error): self = .failed(error)
        case .read: self = .available
        }
    }
}

/// The head's answer and the fields that change what the page can show.
@MainActor
@Observable
final class PlaylistPageHead {
    @ObservationIgnored
    private(set) var answer = DetailReadState<BridgePlaylistHead>.reading

    var facts: Facts? {
        access(keyPath: \.facts)
        return answer.value.map { Facts($0.summary) }
    }

    var navigation: Navigation? {
        access(keyPath: \.navigation)
        return answer.value.map { Navigation($0.summary) }
    }

    var presentation: Presentation? {
        access(keyPath: \.presentation)
        return answer.value.map { Presentation($0.summary) }
    }

    private(set) var status = PlaylistReadStatus.reading
    private(set) var yours = false

    func receive(_ answer: DetailReadState<BridgePlaylistHead>) {
        let previous = self.answer.value?.summary
        let next = answer.value?.summary
        changing(\.facts, from: previous.map(Facts.init), to: next.map(Facts.init)) {
            changing(
                \.navigation,
                from: previous.map(Navigation.init),
                to: next.map(Navigation.init)
            ) {
                changing(
                    \.presentation,
                    from: previous.map(Presentation.init),
                    to: next.map(Presentation.init)
                ) {
                    self.answer = answer
                }
            }
        }
        let status = PlaylistReadStatus(answer)
        if status != self.status { self.status = status }
        let yours = answer.value?.summary.yours ?? false
        if yours != self.yours { self.yours = yours }
    }

    private func changing<Value: Equatable>(
        _ keyPath: KeyPath<PlaylistPageHead, Value>,
        from old: Value,
        to new: Value,
        _ update: () -> Void
    ) {
        if old == new {
            update()
        }
        else {
            withMutation(keyPath: keyPath, update)
        }
    }

    /// The fields the bar and its actions read from the playlist's head.
    struct Navigation: Equatable {
        let name: String
        let cover: BridgePlaylistCover
        let yours: Bool

        init(_ summary: BridgePlaylistSummary) {
            name = summary.card.name
            cover = summary.card.cover
            yours = summary.yours
        }
    }

    /// The picture and byline above the facts that change as tracks come and go.
    struct Presentation: Equatable {
        let id: String
        let name: String
        let cover: BridgePlaylistCover
        let owner: BridgeMemberRef

        init(_ summary: BridgePlaylistSummary) {
            id = summary.card.id
            name = summary.card.name
            cover = summary.card.cover
            owner = summary.owner
        }
    }

    struct Facts: Equatable {
        let count: BridgeCountLabel
        let duration: BridgeDurationUnits?
        let sharing: BridgeSharing?

        init(_ summary: BridgePlaylistSummary) {
            count = summary.card.trackCount
            duration = summary.totalDuration
            sharing = summary.headerSharing
        }
    }
}

@MainActor
@Observable
final class PlaylistOptions {
    var editing = false
    var asksToDelete = false
    private(set) var deleteFailure: DeleteFailure?

    struct DeleteFailure {
        let error: DisplayError
        let dismiss: DismissAction
    }

    /// Delete the playlist and return to Playlists, or offer to retry.
    func delete(_ playlistId: String, writes: PlaylistWrites, dismiss: DismissAction) {
        if deleteFailure != nil { deleteFailure = nil }
        Task {
            do {
                try await writes.delete(playlistId)
                dismiss()
            }
            catch {
                logger.error("delete playlist \(playlistId) failed: \(String(reflecting: error))")
                if let shown = DisplayError(error) {
                    deleteFailure = DeleteFailure(error: shown, dismiss: dismiss)
                }
            }
        }
    }
}
