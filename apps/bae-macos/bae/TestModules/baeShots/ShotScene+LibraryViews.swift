import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import AlbumGrid
@testable import ComponentShots
@testable import Fixtures
@testable import LibraryKit
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

/// The library window as its boards draw its views: the album grid with its
/// album open, empty, scrolled and sorted, the Artists and Composers views,
/// the view menu, and what the player shows around a side's end and a
/// download.
extension ShotScene {
    private static let libraryViewSize = CGSize(width: 1_200, height: 760)
    private static let openAlbumViewSize = CGSize(width: 1_200, height: 1_020)
    private static let recordSidesSize = CGSize(width: 1_200, height: 1_080)

    static let libraryViewScenes: [ShotScene] =
        [
            groupedAlbumsScene, groupedScrolledAlbumsScene,
            inactiveLibraryScene, artistsReadingScene,
        ] + albumGridScenes + openAlbumScenes + creditViewScenes + playerScenes

    private static let albumGridScenes: [ShotScene] = [
        ShotScene(
            id: "mac.library.albums",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumsStage()
        },
        ShotScene(
            id: "mac.library.albums.empty",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumsStage(
                albums: [],
                playback: idlePlayback(),
                configStore: PreviewData.makeConfigStore(
                    libraryFullWidth: false,
                    castEnabled: true,
                    discogsUsable: false
                )
            )
        },
        ShotScene(
            id: "mac.library.albums.no-covers",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumsStage(
                albums: boardAlbums().enumerated()
                    .map { index, album in
                        var album = album
                        if [1, 2, 5].contains(index) {
                            album.album.cover = nil
                        }
                        return album
                    }
            )
        },
        ShotScene(
            id: "mac.library.albums.scrolled",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumsStage(albums: boardAlbums() + laterAlbums()) { host in
                scrollAlbums(in: host, to: 296)
            }
        },
        ShotScene(
            id: "mac.library.albums.sorted-two-fields",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            sortedByTwoFieldsStage()
        },
        ShotScene(
            id: "mac.library.view-menu",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            viewMenuStage()
        },
    ]

    private static let openAlbumScenes: [ShotScene] = [
        ShotScene(
            id: "mac.library.albums.album-open",
            size: openAlbumViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            openAlbumStage()
        },
        ShotScene(
            id: "mac.library.albums.album-two-releases",
            size: openAlbumViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            openAlbumStage(detail: twoReleaseAlbum())
        },
        ShotScene(
            id: "mac.library.albums.album-not-on-this-device",
            size: openAlbumViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            var albums = boardAlbums()
            albums[0].primaryReleaseUnplayable = true
            var detail = boardAlbumDetail()
            detail.shownRelease.playability = onAnasMac
            return openAlbumStage(
                detail: detail,
                albums: albums,
                playback: boardPlayback(
                    trackId: "t-northbound",
                    held: [BridgeTrackSpan(start: 0, end: 0.3)],
                    playing: BoardNowPlaying(
                        title: "Northbound",
                        artist: "Mara Quill",
                        positionMs: 88_000,
                        durationMs: 291_000
                    )
                ),
                showsUnplayableHelp: true
            )
        },
        ShotScene(
            id: "mac.album.record-sides",
            size: recordSidesSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            openAlbumStage(
                detail: recordSidesAlbum(),
                size: recordSidesSize
            ) { host in
                scrollAlbums(in: host, to: 64)
            }
        },
    ]

    private static let creditViewScenes: [ShotScene] = [
        ShotScene(
            id: "mac.library.artists.empty",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            creditsStage(.artists)
        },
        ShotScene(
            id: "mac.library.composers.empty",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            creditsStage(.composers)
        },
        ShotScene(
            id: "mac.library.composers",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            creditsStage(
                .composers,
                composers: [
                    "Ada Lindqvist", "Ines Varga", "Mara Quill", "Odile Fen",
                    "Pell Marsh", "Tomas Brell",
                ]
                .map { name in
                    BridgeComposerSummary(
                        personId: name,
                        name: name,
                        countLine: BridgeCountLabel(
                            key: "core.library.work_count",
                            count: 1
                        ),
                        image: cover(name)
                    )
                }
            )
        },
    ]

    private static let playerScenes: [ShotScene] = [
        ShotScene(
            id: "mac.playback.bar.nothing-played",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumsStage(playback: idlePlayback())
        },
        ShotScene(
            id: "mac.playback.bar.waiting-on-cloud",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumsStage(
                playback: boardPlayback(
                    waitsOnStorage: true,
                    held: [BridgeTrackSpan(start: 0, end: 0.04)],
                    playing: BoardNowPlaying(
                        title: "Low Tide Hours",
                        artist: "Mara Quill",
                        positionMs: 5_000,
                        durationMs: 303_000
                    )
                )
            )
        },
        ShotScene(
            id: "mac.playback.bar.side-ended",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumsStage(
                playback: boardPlayback(
                    pausedBy: .sideEnded(
                        prompt: sideAEnded(secondsLeft: 11.95)
                    )
                )
            )
        },
        ShotScene(
            id: "mac.playback.bar.side-ended-no-pause",
            size: libraryViewSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            sideEndedUncheckedStage()
        },
    ]

    /// The library window on its albums, the whole grid unless `albums` says
    /// otherwise, drawn once its list answers and `isDrawn` agrees.
    private static func albumsStage(
        albums: [BridgeAlbumAppearance] = boardAlbums(),
        playback: PlaybackStore = boardPlayback(),
        configStore: ConfigStore? = nil,
        isDrawn: @escaping @MainActor (NSView) -> Bool = { _ in true }
    ) -> ShotStage {
        let uiStore = UiStore()
        let backing = boardLibraryBacking(uiStore: uiStore, albums: albums)
        return windowStage(
            uiStore: uiStore,
            backing: backing,
            playback: playback,
            configStore: configStore,
            isReady: { backing.session.albums.list?.delivered != nil },
            isDrawn: isDrawn
        )
    }

    private static func windowStage(
        uiStore: UiStore,
        backing: LibraryBacking,
        playback: PlaybackStore,
        size: CGSize = libraryViewSize,
        configStore: ConfigStore? = nil,
        window: AnyView = AnyView(MacMainWindowContainer()),
        isReady: @escaping @MainActor () -> Bool,
        isDrawn: @escaping @MainActor (NSView) -> Bool = { _ in true }
    ) -> ShotStage {
        let images = coverGalleryImages()
        return ShotStage(
            ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: playback,
                images: images,
                configStore: configStore,
                size: size,
                window: window
            ),
            images: images,
            isReady: isReady,
            isDrawn: isDrawn
        )
    }

    /// The grid with its first album open, its page showing `detail`.
    private static func openAlbumStage(
        detail: PreviewAlbum = boardAlbumDetail(),
        albums: [BridgeAlbumAppearance] = boardAlbums(),
        playback: PlaybackStore = boardPlayback(),
        size: CGSize = openAlbumViewSize,
        showsUnplayableHelp: Bool = false,
        isDrawn: @escaping @MainActor (NSView) -> Bool = { _ in true }
    ) -> ShotStage {
        let uiStore = UiStore()
        let answered = AlbumDetailAnswered()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            albums: albums,
            openAlbum: true,
            detailAnswered: answered,
            detail: detail,
            currentTrack: BoardCurrentTrack(playback)
        )
        return windowStage(
            uiStore: uiStore,
            backing: backing,
            playback: playback,
            size: size,
            window: AnyView(
                MacMainWindowContainer(
                    showsUnplayableHelp: showsUnplayableHelp
                )
            ),
            isReady: { answered.answered },
            isDrawn: isDrawn
        )
    }

    /// The albums a grid scrolled by a row shows past the boards' eight.
    private static func laterAlbums() -> [BridgeAlbumAppearance] {
        [
            gridAlbum("Late Arrivals", "The Cold Assassins", 1974),
            gridAlbum("Northbound", "Mara Quill", 1974),
            gridAlbum("Blue Room Sessions", "Ines Varga Trio", 1959),
            gridAlbum("Harbor Bells", "Odile Fen", 1969),
        ]
        .map {
            BridgeAlbumAppearance(
                album: $0,
                primaryReleaseUnplayable: false,
                displayArtistLine: .named($0.artistLine.text)
            )
        }
    }

    /// Scrolls the album grid under `host` to `offset`, and returns whether
    /// it stands there.
    private static func scrollAlbums(
        in host: NSView,
        to offset: CGFloat
    ) -> Bool {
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
            return true
        }
        return false
    }

    /// The grid sorted by artist, then by year newest first.
    private static func sortedByTwoFieldsStage() -> ShotStage {
        guard
            let defaults = UserDefaults(
                suiteName: "fm.bae.shots.sorted-two-fields"
            )
        else {
            preconditionFailure("a named defaults suite always opens")
        }
        defaults.setEncoded(
            [
                BridgeSortCriterion(field: .artist, direction: .ascending),
                BridgeSortCriterion(field: .year, direction: .descending),
            ],
            forKey: "librarySortCriteria"
        )
        let uiStore = UiStore()
        // An ascending first criterion lists the albums the other way round,
        // so they are given reversed to stand in the board's order.
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albums: boardAlbums().reversed(),
            defaults: defaults
        )
        return windowStage(
            uiStore: uiStore,
            backing: backing,
            playback: boardPlayback(),
            isReady: { backing.session.albums.list?.delivered != nil }
        )
    }

    /// The grid with the heading's view menu open and Artists highlighted.
    private static func viewMenuStage() -> ShotStage {
        let uiStore = UiStore()
        let backing = boardLibraryBacking(uiStore: uiStore)
        let images = coverGalleryImages()
        return ShotStage(
            OverWindow.menu(
                MacMenuInPlace(
                    {
                        LibraryModeButtons(selected: .albums) { _ in }
                    },
                    highlighted: 1
                ),
                at: CGPoint(x: 22, y: 174),
                over: ShotScenes.libraryWindow(
                    uiStore: uiStore,
                    backing: backing,
                    playbackStore: boardPlayback(),
                    images: images,
                    size: libraryViewSize
                )
            ),
            images: images
        ) {
            backing.session.albums.list?.delivered != nil
        }
    }

    /// The Artists or Composers view listing `composers`, with nothing
    /// selected.
    private static func creditsStage(
        _ mode: LibraryBrowserMode,
        composers: [BridgeComposerSummary] = []
    ) -> ShotStage {
        let uiStore = UiStore()
        uiStore.setLibraryBrowserMode(mode)
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            composers: composers
        )
        return windowStage(
            uiStore: uiStore,
            backing: backing,
            playback: boardPlayback(),
            isReady: {
                mode == .artists
                    ? backing.session.artists.list?.delivered != nil
                    : backing.session.composers.list?.delivered != nil
            }
        )
    }

    private static func sideAEnded(
        secondsLeft: Double?
    ) -> BridgeSidePausePrompt {
        BridgeSidePausePrompt(
            id: "side-pause",
            ended: .sided(sideLetter: "A"),
            countdown: secondsLeft.map {
                BridgeCountdown(
                    key: "core.playback.pause.side_ended.countdown",
                    until: ShotClock.moment(secondsLeft: $0)
                )
            }
        )
    }

    /// The card without a countdown once its box is cleared. The card starts
    /// with its box checked, and a shot cannot click it, so the card is drawn
    /// from its face over the window it would disable.
    private static func sideEndedUncheckedStage() -> ShotStage {
        let uiStore = UiStore()
        let backing = boardLibraryBacking(uiStore: uiStore)
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(pausedBy: .manual),
            images: images,
            size: libraryViewSize
        )
        return ShotStage(
            window
                .disabled(true)
                .overlay(alignment: .top) {
                    MacSidePause(
                        prompt: sideAEnded(secondsLeft: nil),
                        keepPausing: .constant(false),
                        onAnswer: { _ in }
                    )
                },
            images: images
        ) {
            backing.session.albums.list?.delivered != nil
        }
    }

    /// "Low Tide Hours" on two releases, showing the CD, whose audio is on
    /// Ana's Mac.
    private static func twoReleaseAlbum() -> PreviewAlbum {
        var detail = boardAlbumDetail()
        detail.shownRelease.name = .named(name: "CD")
        detail.shownRelease.playability = onAnasMac
        var reissue = detail.shownRelease
        reissue.id = "rel-board-0-reissue"
        reissue.name = .named(name: "LP · 2014 reissue")
        detail.releases.append(reissue)
        // A track belongs to one release, so the reissue's tracks have ids
        // of their own.
        detail.releaseTrackGroups.append(
            detail.trackGroups.map { group in
                var group = group
                group.tracks = group.tracks.map { track in
                    var track = track
                    track.id += "-reissue"
                    return track
                }
                return group
            }
        )
        return detail
    }

    /// "Low Tide Hours" as a record: its first five tracks on Side A and the
    /// rest on Side B, rated four stars.
    private static func recordSidesAlbum() -> PreviewAlbum {
        var detail = boardAlbumDetail()
        detail.rating = .stars(mine: .four, raters: nil)
        let tracks = detail.tracks
        detail.trackGroups = [
            ("A", tracks.prefix(5)), ("B", tracks.dropFirst(5)),
        ]
        .map { letter, side in
            BridgeTrackGroup(
                heading: .sided(sideLetter: letter),
                tracks: side.enumerated()
                    .map { index, track in
                        var track = track
                        track.positionText = "\(index + 1)"
                        return track
                    },
                totalDuration: nil,
                secondColumnStart: nil
            )
        }
        return detail
    }

    private static var onAnasMac: BridgeReleasePlayability {
        .onOtherDevice(device: .active(name: "Ana’s Mac"))
    }
}
