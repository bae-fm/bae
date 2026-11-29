import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("PlaylistPageContainer")

/// A playlist's page, read live with the person's playlists, which say
/// whether a track's menu offers Add to playlist….
struct PlaylistPageContainer: View {
    let playlistId: String
    let back: Text

    @Environment(Library.self)
    private var library

    var body: some View {
        DetailReadContainer(id: playlistId, open: library.playlistDetail) { state, retry in
            LiveReadContainer(open: library.playlists) { playlists, retryPlaylists in
                PlaylistScreen(
                    back: back,
                    state: state,
                    retry: retry,
                    playlists: playlists,
                    retryPlaylists: retryPlaylists
                )
            }
        }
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
    let back: Text
    let state: DetailReadState<BridgePlaylistDetail>
    let retry: () -> Void
    let playlists: LiveReadState<BridgePlaylistListing>
    let retryPlaylists: () -> Void

    @Environment(Library.self)
    private var library
    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss
    @State
    private var editing = false
    @State
    private var asksToDelete = false
    /// Why the last delete failed, under the bar until the next try.
    @State
    private var deleteFailure: DisplayError?
    /// The track whose Add to playlist sheet shows.
    @State
    private var adding: String?

    var body: some View {
        IosScreen(back: back) {
            if case .read(let detail) = state {
                menu(detail.summary)
            }
        } content: {
            GeometryReader { screen in
                Group {
                    switch state {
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
                                retry: retry
                            )
                        }
                    case .read(let detail):
                        PlaylistEntries(
                            detail: detail,
                            canAddToPlaylists: canCreate,
                            onAddToPlaylist: { adding = $0 }
                        ) {
                            deleteFailureNotice
                        }
                    }
                }
                .environment(\.iosScreenRemainingHeight, screen.size.height)
            }
            .safeAreaInset(edge: .bottom, spacing: 0) { IosNowPlayingBarContainer() }
        }
        .sheet(isPresented: $editing) {
            if case .read(let detail) = state {
                let writes = library.playlistWrites
                let id = detail.summary.id
                PlaylistSheet(
                    title: Text("Edit playlist"),
                    name: detail.summary.name,
                    sharing: detail.summary.sharing
                ) { name, sharing in
                    try await writes.edit(id, name, sharing)
                }
            }
        }
        .sheet(
            item: Binding(
                get: {
                    adding.map {
                        AddToPlaylistSheet(trackId: $0, playlists: playlists, retry: retryPlaylists)
                    }
                },
                set: { if $0 == nil { adding = nil } }
            )
        ) { $0 }
        .confirmationDialog(
            deleteTitle,
            isPresented: $asksToDelete,
            titleVisibility: .visible
        ) {
            Button("Delete", role: .destructive, action: delete)
        } message: {
            Text("bae will delete this playlist from every device. Its tracks stay in the library.")
        }
    }

    /// Whether the person can make playlists, so a track's menu offers Add
    /// to playlist….
    private var canCreate: Bool {
        if case .read(let listing) = playlists { return listing.canCreate }
        return false
    }

    private var deleteTitle: Text {
        if case .read(let detail) = state {
            return Text("Delete \(detail.summary.name)?")
        }
        return Text(verbatim: "")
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
        Menu {
            Button("Shuffle") { playback.playPlaylist(summary.id, nil, true) }
            if summary.yours {
                Button("Edit playlist…") { editing = true }
                Button("Delete playlist…", role: .destructive) { asksToDelete = true }
            }
        } label: {
            Image(systemName: "ellipsis")
                .themeIcon(.medium)
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                .contentShape(Rectangle())
        }
        .foregroundStyle(Theme.accent)
        .accessibilityLabel(Text("Playlist options"))
    }

    /// Delete the playlist; the page returns to Playlists once the delete
    /// succeeds, and a failure keeps it open with why under the bar.
    private func delete() {
        guard case .read(let detail) = state else { return }
        let writes = library.playlistWrites
        let id = detail.summary.id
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
