import BaeKit
import SwiftUI

/// What a track's menu opens over its screen: the track's Credits and the
/// playlists it can go into.
struct TrackMenuOpener {
    /// Open the Credits sheet of the track `trackId` names.
    let credits: (_ trackId: String) -> Void
    /// Open the playlists the track `trackId` names can go into; nil while
    /// the person can make no playlist.
    let addToPlaylist: ((_ trackId: String) -> Void)?
}

extension EnvironmentValues {
    /// What a track's menu opens, from the screen that shows its rows.
    @Entry
    var trackMenuOpener = TrackMenuOpener(
        credits: { _ in preconditionFailure("a track's menu runs inside a track menu host") },
        addToPlaylist: nil
    )
}

/// A track whose Credits sheet shows: its id.
private struct CreditsTrack: Identifiable {
    let id: String
}

/// A screen that shows tracks: it reads the person's playlists, and over
/// its content opens the Credits and Add to playlist sheets that a track's
/// menu asks for (`trackMenuOpener`).
struct TrackMenuHost<Content: View>: View {
    private let content: Content

    @Environment(Library.self)
    private var library
    /// The track whose Credits sheet shows.
    @State
    private var credits: CreditsTrack?
    /// The track whose Add to playlist sheet shows.
    @State
    private var adding: String?

    init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    var body: some View {
        LiveReadContainer(open: library.playlists) { playlists, retry in
            content
                .environment(
                    \.trackMenuOpener,
                    TrackMenuOpener(
                        credits: { credits = CreditsTrack(id: $0) },
                        addToPlaylist: playlists.offersAddToPlaylist ? { adding = $0 } : nil
                    )
                )
                .sheet(item: $credits) { track in
                    TrackCreditsContainer(trackId: track.id)
                }
                .sheet(
                    item: Binding(
                        get: {
                            adding.map {
                                AddToPlaylistSheet(
                                    trackId: $0,
                                    playlists: playlists,
                                    retry: retry
                                )
                            }
                        },
                        set: { if $0 == nil { adding = nil } }
                    )
                ) { $0 }
        }
    }
}
