import BaeKit
import SwiftUI

@testable import bae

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
    ]

    /// The menu a rating-system scene holds open, and which line the pointer
    /// is on.
    private enum OpenMenu {
        case album(highlighted: Int?)
        /// The album's menu with the pointer on Rate, whose submenu is open.
        case albumRate
        case track(highlighted: Int?)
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
        let rated = AlbumDetail(bridge: detail)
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
            images: images
        ) {
            backing.session.albums.list?.delivered != nil
                && detailAnswered.answered
        }
    }

    /// The board's album and its tracks as the person and Ana rated them,
    /// under `system`.
    private static func boardAlbum(
        ratedUnder system: BridgeRatingSystem
    ) -> BridgeAlbumDetail {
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
            MacMenuInPlace(
                {
                    TrackMenu(
                        trackId: album.shownRelease.tracks[0].id,
                        targets: [album.shownRelease.tracks[0].id],
                        picking: nil,
                        onPlay: {},
                        onAddNext: { _ in },
                        onAddToQueue: { _ in },
                        onExportTrack: { _ in },
                        onShowCredits: {},
                        rating: album.shownRelease.tracks[0].rating,
                        onRate: { _ in },
                        onSetHearted: { _ in },
                        playlists: playlistChoices
                    )
                },
                highlighted: highlighted
            )
            .padding(.leading, 520)
            .padding(.top, 668)
        }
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
    private static let playlistChoices = TrackPlaylistChoices(
        listing: BridgePlaylistListing(
            listed: [],
            addTargets: [],
            total: 0,
            addTargetCount: 0,
            canCreate: true
        ),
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
    ) -> BridgeAlbumDetail {
        var detail = boardAlbumDetail()
        detail.rating = albumRating
        var release = detail.releases[0]
        for index in release.tracks.indices {
            release.tracks[index].rating = trackRating
        }
        for (index, value) in stars {
            release.tracks[index].rating = rated(trackRating, value)
        }
        release.trackGroups = release.trackGroups.map { group in
            var group = group
            group.tracks = group.tracks.map { track in
                release.tracks.first { $0.id == track.id } ?? track
            }
            return group
        }
        detail.releases = [release]
        detail.shownRelease = release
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
