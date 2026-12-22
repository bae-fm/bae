import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosPlaylistsPlaylist")

/// A playlist's page and its two live reads.
public struct IosPlaylistsPlaylist: View {
    @CountsBody(IosPlaylistsPlaylist.self)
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
    private var headRetry = DetailReadRetry()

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
            retryHead: headRetry
        )
        .detailReading(
            id: playlistId,
            open: library.playlistReads.playlistHead,
            retry: headRetry,
            receive: head.receive
        )
        .detailReading(
            id: playlistId,
            open: library.playlistReads.playlistEntries,
            retry: entries.retry,
            receive: entries.receive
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
    let retryHead: DetailReadRetry

    @Environment(Library.self)
    private var library
    @Environment(Playback.self)
    private var playback
    @Environment(\.commandCount)
    private var commandCount
    @State
    private var scroll = IosPageScroll()
    @State
    private var options = PlaylistOptions()

    var body: some View {
        IosScreen(back: back) { dismiss in
            let navigation = head.navigation
            return (barSubject(navigation), menu(navigation, dismiss: dismiss))
        } content: {
            VStack(spacing: 0) {
                PlaylistDeleteFailureNotice(playlistId: playlistId, options: options)
                TrackMenuOpenerHost { opener in
                    page(opener)
                }
            }
            .iosMiniPlayerInset {
                IosNowPlayingBarContainer()
            }
        }
        .iosTrackMenuPresentation()
        .environmentSheet(
            readingPresentation: {
                @Bindable
                var options = options
                return $options.editing
            }
        ) {
            if let summary = head.answer.value?.summary {
                let writes = library.playlistWrites
                IosPlaylistsEdit(
                    name: summary.card.name,
                    sharing: summary.card.sharing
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
            unavailable {
                IosContentUnavailable(
                    Text("This playlist is not in your library anymore.")
                )
            }
        case .failed(let error):
            failure(error, retry: retryHead.send)
        case .available:
            switch entries.status {
            case .reading, .missing:
                EmptyView()
            case .failed(let error):
                failure(error, retry: entries.retry.send)
            case .available:
                PlaylistEntries(
                    playlistId: playlistId,
                    entries: entries,
                    opener: opener,
                    head: head,
                    scroll: scroll
                )
                .equatable()
            }
        }
    }

    private func failure(_ error: DisplayError, retry: @escaping () -> Void) -> some View {
        unavailable {
            DetailReadFailure(
                title: Text("Could not load this playlist"),
                error: error,
                retry: retry
            )
        }
    }

    private func unavailable<Content: View>(@ViewBuilder _ content: () -> Content) -> some View {
        let content = content()
        return ScrollView {
            content.frame(maxWidth: .infinity)
        }
        .defaultScrollAnchor(.center, for: .alignment)
    }

    private func barSubject(_ navigation: BridgePlaylistSummary?) -> IosBarSubject? {
        guard let navigation else { return nil }
        let picture: IosLibraryRowArt =
            switch navigation.card.cover {
            case .single(nil): .none
            case .single, .grid: .playlist(navigation.card.cover)
            }
        return IosBarSubject(name: navigation.card.name, picture: picture, scroll: scroll)
    }

    @ViewBuilder
    private func menu(_ navigation: BridgePlaylistSummary?, dismiss: DismissAction)
        -> some View
    {
        if let navigation {
            @Bindable
            var options = options
            IosMoreMenu(label: Text("Playlist options")) {
                Button("Shuffle") { playback.playPlaylist(playlistId, nil, true) }
                if navigation.yours {
                    Divider()
                    Button("Edit playlist…") { options.editing = true }
                    Button("Delete playlist…", role: .destructive) { options.asksToDelete = true }
                }
            }
            .confirmation(
                IosConfirmation(
                    Text("Delete \(navigation.card.name)?"),
                    message: Text(
                        "bae will delete this playlist from every device. Its tracks stay in the library."
                    ),
                    confirm: Text("Delete"),
                    isPresented: $options.asksToDelete
                ) {
                    options.delete(
                        playlistId,
                        writes: library.playlistWrites,
                        dismiss: dismiss,
                        counting: commandCount
                    )
                }
            )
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

    var facts: BridgePlaylistSummary? {
        access(keyPath: \.facts)
        return answer.value?.summary
    }

    var navigation: BridgePlaylistSummary? {
        access(keyPath: \.navigation)
        return answer.value?.summary
    }

    var presentation: BridgePlaylistSummary? {
        access(keyPath: \.presentation)
        return answer.value?.summary
    }

    private(set) var status = PlaylistReadStatus.reading
    private(set) var yours = false

    func receive(_ answer: DetailReadState<BridgePlaylistHead>) {
        let previous = self.answer.value?.summary
        let next = answer.value?.summary
        let factsChanged =
            previous?.card.trackCount != next?.card.trackCount
            || previous?.totalDuration != next?.totalDuration
            || previous?.headerSharing != next?.headerSharing
        let pictureOrNameChanged =
            previous?.card.name != next?.card.name || previous?.card.cover != next?.card.cover
        let navigationChanged = pictureOrNameChanged || previous?.yours != next?.yours
        let presentationChanged = pictureOrNameChanged || previous?.owner != next?.owner
        changing(\.facts, if: factsChanged) {
            changing(\.navigation, if: navigationChanged) {
                changing(\.presentation, if: presentationChanged) {
                    self.answer = answer
                }
            }
        }
        let status = PlaylistReadStatus(answer)
        if status != self.status { self.status = status }
        let yours = next?.yours ?? false
        if yours != self.yours { self.yours = yours }
    }

    private func changing(
        _ keyPath: KeyPath<PlaylistPageHead, BridgePlaylistSummary?>,
        if changed: Bool,
        _ update: () -> Void
    ) {
        if changed {
            withMutation(keyPath: keyPath, update)
        }
        else {
            update()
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
    func delete(
        _ playlistId: String,
        writes: PlaylistWrites,
        dismiss: DismissAction,
        counting commandCount: UnansweredCount?
    ) {
        if deleteFailure != nil { deleteFailure = nil }
        UnansweredCommand.task(counting: commandCount) { [self] in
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
