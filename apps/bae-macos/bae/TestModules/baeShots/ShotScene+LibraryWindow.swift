import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import ScratchDefaults
import SwiftUI

@testable import AlbumGrid
@testable import ComponentShots
@testable import Fixtures
@testable import LibraryKit
@testable import LibraryScreen
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

/// What the boards put in the library window behind the dialogs and notices
/// they draw over it: the albums the boards list, and "Low Tide Hours"
/// playing 1:42 into 5:03.
extension ShotScene {
    /// The library window on its albums as a window behind another app's
    /// window draws: neither key nor main, so its window buttons are grey.
    static var inactiveLibraryScene: ShotScene {
        ShotScene(
            id: "mac.library.albums.inactive",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden, inactive: true)
        ) {
            let uiStore = UiStore()
            let backing = boardLibraryBacking(uiStore: uiStore)
            let images = coverGalleryImages()
            return ShotStage(
                ShotScenes.libraryWindow(
                    uiStore: uiStore,
                    backing: backing,
                    playbackStore: boardPlayback(),
                    images: images,
                    size: CGSize(width: 1200, height: 760)
                ),
                images: images
            ) {
                (backing.session.albums.list?.positionCount ?? 0) > 0
            }
        }
    }

    static let groupedAlbumsScene = ShotScene(
        id: "mac.library.albums.grouped",
        size: CGSize(width: 1200, height: 760),
        frame: .window(title: "bae", titleBar: .hidden)
    ) {
        let rows = [
            gridAlbum("Paper Lanterns", "The Cold Assassins", 1971),
            gridAlbum("Long Weekend", "The Cold Assassins", 1976),
            gridAlbum("Late Arrivals", "The Cold Assassins", 1974),
            gridAlbum("Small Hours", "Tomas Brell", 1965),
        ]
        .map {
            BridgeAlbumAppearance(
                album: $0,
                primaryReleaseUnplayable: false,
                displayArtistLine: nil
            )
        }
        let sections = [
            BridgeLibraryBrowseSection(
                id: "artist-cold-assassins",
                title: "The Cold Assassins",
                image: cover("The Cold Assassins"),
                firstPosition: 0,
                albumCount: 3,
                artistLines: [false, false, false]
            ),
            BridgeLibraryBrowseSection(
                id: "artist-tomas-brell",
                title: "Tomas Brell",
                image: cover("Tomas Brell"),
                firstPosition: 3,
                albumCount: 1,
                artistLines: [false]
            ),
        ]
        return groupedStage(rows, sections: sections)
    }

    /// The library window on its albums `rows`, grouped by artist under
    /// `sections`.
    private static func groupedStage(
        _ rows: [BridgeAlbumAppearance],
        sections: [BridgeLibraryBrowseSection],
        isDrawn: @escaping @MainActor (NSView) -> Bool = { _ in true }
    ) -> ShotStage {
        let library = Library(
            albumList: { _, _ in
                .fixed(
                    rows,
                    answers: UnansweredCount(),
                    sections: sections,
                    extra: .albums(
                        .albumGrid(
                            canShuffle: true,
                            grouped: true,
                            everyCardShowsArtistLine: false
                        )
                    )
                )
            },
            // The scroll keeps an album on top, which the grid asks core to
            // place.
            albumPlaceReads: boardAlbumPlaces(rows, sections),
            playlistReads: PlaylistReads(
                playlists: LibraryView.noPlaylists,
                playlistAddTargets: LibraryView.noPlaylistAddTargets,
                playlistsEmpty: { _ in .fixed(true) },
                canCreatePlaylist: LibraryView.canCreatePlaylist
            )
        )
        let uiStore = UiStore()
        let session = LibraryBrowseSession(
            library: library,
            uiStore: uiStore,
            defaults: ScratchDefaults()
        )
        session.setGroupAlbumsByArtist(true)
        let images = coverStore()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: LibraryBacking(library: library, session: session),
            playbackStore: boardPlayback(),
            images: images,
            size: CGSize(width: 1200, height: 760)
        )
        return ShotStage(
            window,
            images: images,
            isReady: {
                session.albums.list?.delivered != nil
                    && session.albums.list?.sections == sections
            },
            isDrawn: isDrawn
        )
    }

    /// The grouped grid scrolled until the first artist's heading has left
    /// it, with that artist's strip pinned under the collapsed heading.
    static let groupedScrolledAlbumsScene = ShotScene(
        id: "mac.library.albums.grouped-scrolled",
        size: CGSize(width: 1200, height: 760),
        frame: .window(title: "bae", titleBar: .hidden)
    ) {
        let rows = [
            gridAlbum("Low Tide Hours", "Mara Quill", 1992),
            gridAlbum("Field Recordings", "Mara Quill", 1979),
            gridAlbum("Northbound", "Mara Quill", 1974),
            gridAlbum("Driftwood", "Mara Quill", 1972),
            gridAlbum("Copper Sky", "Odile Fen", 1972),
            gridAlbum("Winter Kitchen", "Odile Fen", 1971),
            gridAlbum("Small Hours", "Tomas Brell", 1965),
        ]
        .map {
            BridgeAlbumAppearance(
                album: $0,
                primaryReleaseUnplayable: false,
                displayArtistLine: nil
            )
        }
        let sections = [
            BridgeLibraryBrowseSection(
                id: "artist-mara-quill",
                title: "Mara Quill",
                image: cover("Mara Quill"),
                firstPosition: 0,
                albumCount: 4,
                artistLines: [false, false, false, false]
            ),
            BridgeLibraryBrowseSection(
                id: "artist-odile-fen",
                title: "Odile Fen",
                image: cover("Odile Fen"),
                firstPosition: 4,
                albumCount: 2,
                artistLines: [false, false]
            ),
            BridgeLibraryBrowseSection(
                id: "artist-tomas-brell",
                title: "Tomas Brell",
                image: cover("Tomas Brell"),
                firstPosition: 6,
                albumCount: 1,
                artistLines: [false]
            ),
        ]
        return groupedStage(rows, sections: sections) { host in
            scrollGrid(in: host, to: 160)
        }
    }

    /// Scrolls the grid under `host` to `offset`, as the board draws it, and
    /// returns whether it stands there with a strip pinned.
    private static func scrollGrid(in host: NSView, to offset: CGFloat) -> Bool
    {
        var views = [host]
        while let view = views.popLast() {
            guard let grid = view as? AlbumGridDocumentView,
                let scrollView = grid.enclosingScrollView
            else {
                views.append(contentsOf: view.subviews)
                continue
            }
            let clip = scrollView.contentView
            if abs(clip.bounds.origin.y - offset) >= 0.5 {
                clip.setBoundsOrigin(NSPoint(x: 0, y: offset))
                scrollView.reflectScrolledClipView(clip)
                return false
            }
            return grid.pinned.view?.isHidden == false
        }
        return false
    }

    /// The Artists list while the selected artist's page is still reading:
    /// the page's read answers nothing, so the pane shows its empty page.
    static var artistsReadingScene: ShotScene {
        ShotScene(
            id: "mac.library.artists.reading",
            size: CGSize(width: 1200, height: 1140),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            let uiStore = UiStore()
            uiStore.setLibraryBrowserMode(.artists)
            let artists = [
                ("Juno Vale", 3), ("Mara Quill", 4),
                ("Northlight String Quartet", 2), ("Odile Fen", 2),
                ("Tomas Brell", 1),
            ]
            .map { artistSummary($0.0, albums: UInt64($0.1)) }
            let library = Library(
                albumList: boardAlbumList(boardAlbums(), sections: []),
                albumPlaceReads: boardAlbumPlaces(boardAlbums(), []),
                artistList: { _ in
                    .fixed(artists, answers: UnansweredCount())
                },
                playlistReads: PlaylistReads(
                    playlists: LibraryView.noPlaylists,
                    playlistAddTargets: LibraryView.noPlaylistAddTargets,
                    playlistsEmpty: { _ in .fixed(true) },
                    canCreatePlaylist: LibraryView.canCreatePlaylist
                ),
                personReads: PersonReads(
                    openPage: { _ in () },
                    head: { .fixed(answers: UnansweredCount()) { _ in nil } },
                    sections: { _, _ in
                        .fixed(BridgePersonSections(sections: []))
                    },
                    listing: { _, _ in .fixed(.ofLibrary([])) },
                    shownText: { _, _ in
                        .fixed(
                            BridgePersonShownText(
                                bio: nil,
                                links: nil,
                                discogsPage: nil
                            )
                        )
                    }
                )
            )
            let session = LibraryBrowseSession(
                library: library,
                uiStore: uiStore,
                defaults: ScratchDefaults()
            )
            session.start()
            session.selectArtist("Juno Vale")
            let images = coverStore()
            let window = ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: LibraryBacking(library: library, session: session),
                playbackStore: boardPlayback(
                    held: [BridgeTrackSpan(start: 0, end: 0.4)],
                    playing: BoardNowPlaying(
                        title: "Glass Weather",
                        artist: "Juno Vale",
                        positionMs: 72_000,
                        durationMs: 281_000
                    )
                ),
                images: images,
                size: CGSize(width: 1200, height: 1140)
            )
            return ShotStage(window, images: images) {
                session.artists.list?.delivered != nil
            }
        }
    }

    /// The bar with nothing playing, at the volume the boards' bar draws.
    static func idlePlayback() -> PlaybackStore {
        let store = PlaybackStore()
        store.showSettings(volume: 0.7, isMuted: false, repeatMode: .off)
        return store
    }

}
