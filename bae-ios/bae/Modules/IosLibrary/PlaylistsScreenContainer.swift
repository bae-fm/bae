import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The Playlists screen: one row per playlist, the person's own and the
/// ones others shared, each with its picture, name, track count and who
/// sees it, opening its page; then New playlist while the person can make
/// one. With none it says "No playlists yet" over New playlist, or with no
/// profile "Playlists appear once you have a profile." New playlist opens
/// the playlist's sheet, and the playlist it makes opens its page.
public struct PlaylistsScreenContainer: View {
    @CountsBody(PlaylistsScreenContainer.self)
    private var countsBody

    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var creating = false

    public init(
        back: Text
    ) {
        self.back = back
    }

    public var body: some View {
        IosScreen(Text("Playlists"), back: back) {
            GeometryReader { screen in
                ScrollView {
                    LiveReadContainer(open: library.playlistReads.playlists) { state, retry in
                        switch state {
                        case .reading:
                            EmptyView()
                        case .failed(let error):
                            DetailReadFailure(
                                title: Text("Could not load your playlists"),
                                error: error,
                                retry: retry
                            )
                        case .read(let list):
                            canCreateRead(list)
                        }
                    }
                    .environment(\.iosScreenRemainingHeight, screen.size.height)
                }
            }
        }
        .environmentSheet(isPresented: $creating) {
            let writes = library.playlistWrites
            PlaylistSheet(title: Text("New playlist")) { name, sharing in
                let id = try await writes.createOfPicked(.release, name, sharing, [])
                open(.playlist(id: id))
            }
        }
        .countsLayout(countsBody)
    }

    /// `playlists` with the New playlist button, which shows once the
    /// person's read of whether they can make a playlist has answered.
    private func canCreateRead(_ list: BridgePlaylistList) -> some View {
        LiveReadContainer(open: library.playlistReads.canCreatePlaylist) { state, retry in
            switch state {
            case .reading:
                EmptyView()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load your playlists"),
                    error: error,
                    retry: retry
                )
            case .read(let canCreate):
                content(list, canCreate: canCreate)
            }
        }
    }

    @ViewBuilder
    private func content(_ list: BridgePlaylistList, canCreate: Bool) -> some View {
        if list.count == 0 {
            if canCreate {
                IosContentUnavailable(Text("No playlists yet")) { newPlaylist }
                    .iosFillsScreen()
            }
            else {
                IosContentUnavailable(Text("Playlists appear once you have a profile."))
                    .iosFillsScreen()
            }
        }
        else {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(list.playlists, id: \.playlist.id) { row in
                    let playlist = row.playlist
                    IosLibraryRow(
                        title: playlist.name,
                        subtitle: FactList.joined([
                            playlist.trackCount.localizedLine, playlist.sharing.label,
                        ]),
                        art: .playlist(playlist.cover)
                    ) {
                        open(.playlist(id: playlist.id))
                    }
                }
                if canCreate {
                    newPlaylist
                        .padding(.vertical, ThemeSpace.related)
                        .padding(.horizontal, ThemeSpace.edge)
                }
            }
        }
    }

    private var newPlaylist: some View {
        IosButton(Text("New playlist"), kind: .tinted) { creating = true }
    }
}
