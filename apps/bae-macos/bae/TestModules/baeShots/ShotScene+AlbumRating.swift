import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import AlbumPage
@testable import AlbumTracks
@testable import ComponentShots
@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeAppTestSupport

extension ShotScene {
    /// The album page with its rating under each system, its menu open:
    /// under Stars with Rate's submenu open, the person's four stars checked
    /// under "You · Ana rated it 5" (`mac.album.rating`), then under the
    /// Heart and None systems (`mac.album.rating.heart` and `.none`), and a
    /// track's menu under each (`mac.album.track-menu-heart` and `-none`).
    static let albumRatingScenes: [ShotScene] = [
        ShotScene(
            id: "mac.album.rating",
            size: albumRatingSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ratingSystemStage(system: .stars, menu: .albumRate)
        },
        ShotScene(
            id: "mac.album.rating.heart",
            size: albumRatingSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ratingSystemStage(system: .heart, menu: .album(highlighted: 5))
        },
        ShotScene(
            id: "mac.album.rating.none",
            size: albumRatingSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ratingSystemStage(system: .hidden, menu: .album(highlighted: nil))
        },
        ShotScene(
            id: "mac.album.track-menu-heart",
            size: albumRatingSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ratingSystemStage(system: .heart, menu: .track(highlighted: 4))
        },
        ShotScene(
            id: "mac.album.track-menu-none",
            size: albumRatingSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ratingSystemStage(system: .hidden, menu: .track(highlighted: nil))
        },
        ShotScene(
            id: "mac.album.track-menu-rate",
            size: albumRatingSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ratingSystemStage(system: .stars, menu: .trackRate)
        },
        ShotScene(
            id: "mac.playlists.add-to-playlist",
            size: albumRatingSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ratingSystemStage(system: .stars, menu: .addToPlaylist)
        },
    ]

    /// The menu a rating-system scene holds open, and which line the pointer
    /// is on.
    private enum OpenMenu {
        case album(highlighted: Int?)
        /// The album's menu with the pointer on Rate, whose submenu is open.
        case albumRate
        case track(highlighted: Int?)
        /// A track's menu with the pointer on Rate, whose submenu is open.
        case trackRate
        /// A track's menu with the pointer on Add to playlist, whose submenu
        /// is open.
        case addToPlaylist
    }

    private static let albumRatingSize = CGSize(width: 1_200, height: 1_020)

    /// The album page under the rating system `system` for its albums and its
    /// tracks, rated as the boards draw it, with `menu` open.
    @MainActor
    private static func ratingSystemStage(
        system: BridgeRatingSystem,
        menu: OpenMenu
    ) -> ShotStage {
        let size = albumRatingSize
        let uiStore = UiStore()
        var detail = boardAlbum(ratedUnder: system)
        // These two boards leave the album and its tracks unrated, but for
        // the first track's five stars on the one that rates it.
        if case .trackRate = menu {
            detail = unratedBoardAlbum(trackStars: [0: .five])
        }
        if case .addToPlaylist = menu {
            detail = unratedBoardAlbum(trackStars: [:])
        }
        if case .track = menu, case .heart = detail.rating {
            // The track menu boards draw the album unhearted.
            detail.rating = .heart(hearted: false, hearters: [])
        }
        let detailAnswered = AlbumDetailAnswered()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            openAlbum: true,
            detailAnswered: detailAnswered,
            detail: detail
        )
        let images = coverGalleryImages()
        let rated = detail.detail
        return ShotStage(
            ZStack(alignment: .topLeading) {
                ShotScenes.libraryWindow(
                    uiStore: uiStore,
                    backing: backing,
                    playbackStore: boardPlayback(),
                    images: images,
                    size: size
                )
                openMenu(menu, album: rated)
            },
            images: images,
            isReady: {
                backing.session.albums.list?.delivered != nil
                    && detailAnswered.answered
            }
        )
    }

    /// The board's album and its tracks as the person and Ana rated them,
    /// under `system`.
    private static func boardAlbum(
        ratedUnder system: BridgeRatingSystem
    ) -> PreviewAlbum {
        switch system {
        case .stars:
            ratedBoardAlbum()
        case .heart:
            ratedBoardAlbum(
                albumRating: .heart(
                    hearted: true,
                    hearters: [.you, .member(name: "Ana")]
                ),
                trackRating: .heart(hearted: false),
                trackStars: [0: .five, 1: .two, 3: .four, 6: .three]
            )
        case .hidden:
            ratedBoardAlbum(
                albumRating: .hidden,
                trackRating: .hidden,
                trackStars: [0: .five, 1: .two, 3: .four, 6: .three]
            )
        }
    }

    private static func unratedBoardAlbum(
        trackStars: [Int: BridgeStars]
    ) -> PreviewAlbum {
        ratedBoardAlbum(
            albumRating: .stars(mine: nil, raters: []),
            trackStars: trackStars
        )
    }

    @ViewBuilder
    private static func openMenu(
        _ menu: OpenMenu,
        album: AlbumDetail
    ) -> some View {
        switch menu {
        case .album(let highlighted):
            albumMenu(album, highlighted: highlighted)
        case .albumRate:
            // Rate is the menu's fifth line, after Shuffle, Play next, Add
            // to queue and a divider; its submenu opens beside it.
            albumMenu(album, highlighted: 4)
            MacMenuInPlace({ rateSubmenu(album) })
                .padding(.leading, 626)
                .padding(.top, 696)
        case .track(let highlighted):
            trackMenuInPlace(
                trackMenu(album, playlists: playlistChoices),
                highlighted: highlighted,
                top: 668
            )
        case .trackRate:
            // Rate is the menu's fifth line, its submenu open beside it.
            let lines = trackMenu(album, playlists: playlistChoices)
            trackMenuInPlace(lines, highlighted: 4, top: 668)
            submenu(String(localized: "Rate"), of: lines.entries, top: 740)
        case .addToPlaylist:
            // Add to playlist is the line under Rate.
            let lines = trackMenu(album, playlists: boardPlaylists)
            trackMenuInPlace(lines, highlighted: 5, top: 668)
            submenu(
                String(localized: "Add to playlist"),
                of: lines.entries,
                top: 764
            )
        }
    }

    /// The menu of the album's first track.
    private static func trackMenu(
        _ album: AlbumDetail,
        playlists: TrackPlaylistChoices
    ) -> TrackMenu {
        TrackMenu(
            trackId: album.tracks[0].id,
            targets: [album.tracks[0].id],
            picking: nil,
            onPlay: {},
            onAddNext: { _ in },
            onAddToQueue: { _ in },
            onExportTrack: { _ in },
            onShowCredits: {},
            rating: album.tracks[0].rating,
            onRate: { _ in },
            onSetHearted: { _ in },
            playlists: playlists
        )
    }

    private static func trackMenuInPlace(
        _ menu: TrackMenu,
        highlighted: Int?,
        top: CGFloat
    ) -> some View {
        MacMenuInPlace({ menu.entries }, highlighted: highlighted)
            .padding(.leading, 520)
            .padding(.top, top)
    }

    /// The submenu titled `title` of `entries`, open beside its menu.
    private static func submenu(
        _ title: String,
        of entries: [MacMenuEntry],
        top: CGFloat
    ) -> some View {
        let lines = entries.lazy.compactMap { entry -> [MacMenuEntry]? in
            guard case .submenu(title, let items, _) = entry else {
                return nil
            }
            return items
        }
        guard let items = lines.first else {
            preconditionFailure("the track's menu has a \(title) submenu")
        }
        return MacMenuInPlace({ items })
            .padding(.leading, 672)
            .padding(.top, top)
    }

    /// The album's menu, open under its ⋯, with the pointer on the line at
    /// `highlighted`.
    private static func albumMenu(
        _ album: AlbumDetail,
        highlighted: Int?
    ) -> some View {
        MacMenuInPlace(
            {
                AlbumMenu(
                    offersSetAsPrimary: false,
                    rating: album.rating,
                    onRate: { _ in },
                    onSetHearted: { _ in },
                    onShuffle: {},
                    onAddNext: {},
                    onAddToQueue: {},
                    onEdit: {},
                    onOpenStorage: {},
                    onExport: {},
                    onSaveAs: {},
                    onSetPrimaryRelease: {},
                    onDeleteRelease: {},
                    onDeleteAlbum: {}
                )
            },
            highlighted: highlighted
        )
        .padding(.leading, 478)
        .padding(.top, 612)
    }

    /// The lines of the album menu's Rate submenu.
    private static func rateSubmenu(_ album: AlbumDetail) -> [MacMenuEntry] {
        guard case .stars(let mine, let raters) = album.rating,
            case .submenu(_, let items, _) = RateMenu(
                stars: mine,
                raters: raters,
                onRate: { _ in }
            )
            .entries.first
        else { return [] }
        return items
    }

    /// The playlists a track menu offers to add its track to: none made yet,
    /// so the menu ends in New playlist….
    /// The board's four playlists as Add to playlist lists them.
    private static var boardPlaylists: TrackPlaylistChoices {
        let cards = ["Late night", "Kitchen radio", "Running", "For Ana"]
            .map { name in
                BridgePlaylistCard(
                    id: name,
                    name: name,
                    sharing: .household,
                    trackCount: BridgeCountLabel(
                        key: "core.library.track_count",
                        count: 1
                    ),
                    cover: .single(cover: cover("Copper Sky"))
                )
            }
        return TrackPlaylistChoices(
            targets: cards,
            targetCount: UInt64(cards.count),
            canCreate: true,
            onAdd: { _, _ in },
            onNewPlaylist: { _ in }
        )
    }

    private static let playlistChoices = TrackPlaylistChoices(
        targets: [],
        targetCount: 0,
        canCreate: true,
        onAdd: { _, _ in },
        onNewPlaylist: { _ in }
    )

    /// The board's album as the person and Ana rated it, its tracks rated as
    /// `trackRating` says by default and with the stars the person gave tracks
    /// 1, 4 and 7 where `trackStars` gives them.
    private static func ratedBoardAlbum(
        albumRating: BridgeAlbumRating = .stars(
            mine: .four,
            raters: [.you, .member(name: "Ana", stars: .five)]
        ),
        trackRating: BridgeTrackRating = .stars(mine: nil),
        trackStars stars: [Int: BridgeStars] = [0: .five, 3: .four, 6: .three]
    ) -> PreviewAlbum {
        var detail = boardAlbumDetail()
        detail.rating = albumRating
        var position = 0
        detail.trackGroups = detail.trackGroups.map { group in
            var group = group
            group.tracks = group.tracks.map { track in
                var track = track
                track.rating =
                    stars[position].map { rated(trackRating, $0) }
                    ?? trackRating
                position += 1
                return track
            }
            return group
        }
        return detail
    }

    /// `base`, the track's rating when unrated, as it shows `stars`.
    private static func rated(
        _ base: BridgeTrackRating,
        _ stars: BridgeStars
    ) -> BridgeTrackRating {
        switch base {
        case .hidden: .hidden
        case .stars: .stars(mine: stars)
        case .heart: .heart(hearted: stars.number >= 3)
        }
    }
}
