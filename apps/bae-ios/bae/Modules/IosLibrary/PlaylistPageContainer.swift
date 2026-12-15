import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("PlaylistPageContainer")

/// A playlist's page, read live, with the sheets a track's menu opens over
/// it.
public struct PlaylistPageContainer: View {
    @CountsBody(PlaylistPageContainer.self)
    private var countsBody

    let playlistId: String
    let back: Text

    public init(
        playlistId: String,
        back: Text
    ) {
        self.playlistId = playlistId
        self.back = back
    }

    @Environment(Library.self)
    private var library

    public var body: some View {
        DetailReadContainer(id: playlistId, open: library.playlistReads.playlistHead) {
            head,
            retryHead in
            DetailReadContainer(id: playlistId, open: library.playlistReads.playlistEntries) {
                entries,
                retryEntries in
                TrackMenuHost { opener in
                    PlaylistScreen(
                        back: back,
                        head: head,
                        entries: entries,
                        retryHead: retryHead,
                        retryEntries: retryEntries,
                        opener: opener
                    )
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// A playlist's page with its bar: Back, and More, "Playlist options" to
/// VoiceOver, with Shuffle, then for the owner Edit playlist… and Delete
/// playlist…; the playlist's head with Play; and its entries, each with
/// its menu. A tap on an entry plays the playlist from it. Delete asks
/// first; a delete that succeeds returns to Playlists, and one that fails
/// shows why under the bar. A playlist deleted while its page shows says
/// so in the page's middle.
private struct PlaylistScreen: View {
    @CountsBody(PlaylistScreen.self)
    private var countsBody

    let back: Text
    let head: DetailReadState<BridgePlaylistHead>
    let entries: DetailReadState<[BridgePlaylistEntryRow]>
    let retryHead: () -> Void
    let retryEntries: () -> Void
    let opener: TrackMenuOpener

    @Environment(Library.self)
    private var library
    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss
    /// How far the page has scrolled, which only the bar's title reads.
    @State
    private var scroll = IosPageScroll()
    @State
    private var editing = false
    @State
    private var asksToDelete = false
    /// Why the last delete failed, under the bar until the next try.
    @State
    private var deleteFailure: DisplayError?

    var body: some View {
        IosScreen(back: back, subject: barSubject) {
            if case .read(let head) = head {
                menu(head.summary)
            }
        } content: {
            GeometryReader { screen in
                Group {
                    switch head {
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
                        ScrollView {
                            DetailReadFailure(
                                title: Text("Could not load this playlist"),
                                error: error,
                                retry: retryHead
                            )
                        }
                    case .read(let head):
                        entriesPage(head)
                    }
                }
                .environment(\.iosScreenRemainingHeight, screen.size.height)
            }
            .safeAreaInset(edge: .bottom, spacing: 0) {
                IosNowPlayingBarContainer().iosMiniPlayerPlacement()
            }
        }
        .environmentSheet(isPresented: $editing) {
            if case .read(let head) = head {
                let writes = library.playlistWrites
                let id = head.summary.card.id
                PlaylistSheet(
                    title: Text("Edit playlist"),
                    name: head.summary.card.name,
                    sharing: head.summary.card.sharing
                ) { name, sharing in
                    try await writes.edit(id, name, sharing)
                }
            }
        }
        .confirmationDialog(
            deleteTitle,
            isPresented: $asksToDelete,
            titleVisibility: .visible
        ) {
            Button("Delete", role: .destructive, action: delete)
        } message: {
            Text("bae will delete this playlist from every device. Its tracks stay in the library.")
        }
        .countsLayout(countsBody)
    }

    /// The playlist in the bar, once the page has read it: with no picture
    /// where the playlist has no cover.
    private var barSubject: IosBarSubject? {
        guard case .read(let head) = head else { return nil }
        let picture: IosLibraryRowArt =
            switch head.summary.card.cover {
            case .single(nil): .none
            case .single, .grid: .playlist(head.summary.card.cover)
            }
        return IosBarSubject(name: head.summary.card.name, picture: picture, scroll: scroll)
    }

    private var deleteTitle: Text {
        if case .read(let head) = head {
            return Text("Delete \(head.summary.card.name)?")
        }
        return Text(verbatim: "")
    }

    /// The page's head and entries, once its entries are read.
    @ViewBuilder
    private func entriesPage(_ head: BridgePlaylistHead) -> some View {
        switch entries {
        case .reading, .missing:
            EmptyView()
        case .failed(let error):
            ScrollView {
                DetailReadFailure(
                    title: Text("Could not load this playlist"),
                    error: error,
                    retry: retryEntries
                )
            }
        case .read(let entries):
            PlaylistEntries(head: head, entries: entries, opener: opener, scroll: scroll) {
                deleteFailureNotice
            }
        }
    }

    @ViewBuilder
    private var deleteFailureNotice: some View {
        if let deleteFailure {
            IosNotice(
                Text(verbatim: deleteFailure.line),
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

    private func menu(_ summary: BridgePlaylistSummary) -> some View {
        IosMoreMenu(label: Text("Playlist options")) {
            Button("Shuffle") { playback.playPlaylist(summary.card.id, nil, true) }
            if summary.yours {
                Button("Edit playlist…") { editing = true }
                Button("Delete playlist…", role: .destructive) { asksToDelete = true }
            }
        }
    }

    /// Delete the playlist; the page returns to Playlists once the delete
    /// succeeds, and a failure keeps it open with why under the bar.
    private func delete() {
        guard case .read(let head) = head else { return }
        let writes = library.playlistWrites
        let id = head.summary.card.id
        deleteFailure = nil
        Task {
            do {
                try await writes.delete(id)
                dismiss()
            }
            catch {
                logger.error("delete playlist \(id) failed: \(String(reflecting: error))")
                deleteFailure = DisplayError(error)
            }
        }
    }
}
