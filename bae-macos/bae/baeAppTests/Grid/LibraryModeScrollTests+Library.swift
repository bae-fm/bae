import BaeKit
import SwiftUI

@testable import bae

/// The library the Library's view-switch tests host: eighty artists, eighty
/// composers and the stock albums, with each of the three reads answering
/// rows, nothing or a failure.
extension LibraryModeScrollTests {
    static func people(_ kind: String) -> [String] {
        (0..<80).map { "\(kind) \($0)" }
    }

    static func artists() -> [BridgeArtistSummary] {
        people("Artist")
            .map { name in
                BridgeArtistSummary(
                    personId: name,
                    name: name,
                    countLine: BridgeCountLabel(
                        key: "core.library.album_count",
                        count: 1
                    ),
                    image: nil
                )
            }
    }

    static func composers() -> [BridgeComposerSummary] {
        people("Composer")
            .map { name in
                BridgeComposerSummary(
                    personId: name,
                    name: name,
                    countLine: BridgeCountLabel(
                        key: "core.library.work_count",
                        count: 1
                    ),
                    linkedReleaseCount: 1,
                    image: nil
                )
            }
    }

    /// What the library's composers read answers.
    enum ComposersRead: CaseIterable {
        case listed
        case empty
        case unreadable
    }

    /// What the library's albums read answers.
    enum AlbumsRead: CaseIterable {
        case listed
        case empty
        case unreadable
    }

    private nonisolated static let busy = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The library file is busy."
    )

    private nonisolated static func albumQueries(
        _ read: AlbumsRead,
        albums: [BridgeAlbumAppearance]
    ) -> BridgeListQueries<BridgeAlbumAppearance> {
        switch read {
        case .listed, .empty:
            return .fixed(
                read == .listed ? albums : [],
                answers: UnansweredCount(),
                sections: [],
                extra: .albumGrid(
                    canShuffle: true,
                    grouped: false,
                    everyCardShowsArtistLine: true
                )
            )
        case .unreadable:
            return .failing(busy, answers: UnansweredCount())
        }
    }

    private nonisolated static func composerQueries(
        _ read: ComposersRead,
        composers: [BridgeComposerSummary]
    ) -> BridgeListQueries<BridgeComposerSummary> {
        switch read {
        case .listed:
            .fixed(composers, answers: UnansweredCount())
        case .empty:
            .fixed([], answers: UnansweredCount())
        case .unreadable:
            .failing(busy, answers: UnansweredCount())
        }
    }

    static func library(
        composers composersRead: ComposersRead = .listed,
        albums albumsRead: AlbumsRead = .listed
    ) -> Library {
        let artists = Self.artists()
        let composers = Self.composers()
        let albums = HostedAlbumGrid.albums.map {
            BridgeAlbumAppearance(
                album: $0,
                primaryReleaseUnplayable: false,
                displayArtistLine: $0.artistLine
            )
        }
        return Library(
            albumList: { _, _ in
                albumQueries(albumsRead, albums: albums)
            },
            albumPlaceReads: { _, _, _, _ in .fixed(nil) },
            composerList: { _ in
                composerQueries(composersRead, composers: composers)
            },
            artistList: { _ in
                .fixed(artists, answers: UnansweredCount())
            },
            playlistReads: PlaylistReads(
                playlists: LibraryView.noPlaylists,
                playlistAddTargets: LibraryView.noPlaylistAddTargets,
                canCreatePlaylist: LibraryView.canCreatePlaylist
            ),
            personReads: PersonReads(
                head: { .fixed(answers: UnansweredCount()) { _ in nil } },
                sections: { _, _ in
                    .fixed(BridgePersonSections(sections: []))
                },
                shownText: { _, _ in
                    .fixed(BridgePersonShownText(bio: nil, links: nil))
                }
            )
        )
    }
}
