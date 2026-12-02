import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `MacAlbumHeader` at rest, over two releases, on another Mac's disk with and
    /// without its help tag,
    /// rated, rated under the Heart and None systems, with its menu open,
    /// and with no year.
    static let macAlbumHeaderScenes: [ShotScene] = [
        albumHeader("mac.component.album-header.resting", panelDetail()),
        albumHeader(
            "mac.component.album-header.two-releases",
            panelDetail(releases: ["CD", "LP"])
        ),
        albumHeader(
            "mac.component.album-header.unplayable",
            panelDetail(playability: onAnasMac)
        ),
        albumHeader(
            "mac.component.album-header.unplayable-hovered",
            panelDetail(playability: onAnasMac),
            height: 278,
            showsUnplayableHelp: true
        ),
        albumHeader(
            "mac.component.album-header.rated",
            panelDetail(rating: ratedByYouAndAna)
        ),
        albumHeader(
            "mac.component.album-header.heart-system",
            panelDetail(rating: heartedByYouAndAna)
        ),
        albumHeader(
            "mac.component.album-header.none-system",
            panelDetail(rating: .hidden)
        ),
        albumHeader(
            "mac.component.album-header.options-open",
            panelDetail(),
            height: 340,
            optionsOpen: true
        ),
        albumHeader(
            "mac.component.album-header.no-year",
            panelDetail(year: nil)
        ),
        // The release's lines under the title, over the buttons, and the head
        // the Details sheet draws, with no buttons.
        releaseLinesHeader(
            "mac.component.album-header.release-lines",
            panelDetail(),
            height: 260,
            actions: true
        ),
        releaseLinesHeader(
            "mac.component.album-header.no-actions",
            panelDetail(),
            height: 150,
            actions: false
        ),
    ]

    private static func albumHeader(
        _ id: String,
        _ detail: AlbumDetail,
        height: CGFloat = 250,
        optionsOpen: Bool = false,
        showsUnplayableHelp: Bool = false
    ) -> ShotScene {
        component(id, width: 540, height: height) {
            MacAlbumHeader(
                title: detail.album.title,
                artist: detail.album.artistLine.text,
                year: detail.album.year,
                detail: detail,
                currentReleaseId: nil,
                onSelectRelease: { _ in },
                onPlay: {},
                onShowDetails: {},
                rating: detail.rating,
                showsUnplayableHelp: showsUnplayableHelp
            ) {
                MacMenuItem("Edit…") {}
                MacMenuItem("Change cover…") {}
                MacMenuItem("Storage…") {}
                MacMenuItem.divider
                MacMenuItem("Delete album…") {}
            }
            .frame(width: 540, alignment: .leading)
            .overlay(alignment: .topLeading) {
                if optionsOpen {
                    // Under the ⋯, which follows Play: the menu's right edge
                    // is the ⋯'s (85.5 pt in) and its top is 4 pt below it
                    // (141 pt down), so it reaches left of the header.
                    MacMenuInPlace(
                        {
                            MacMenuItem("Edit…") {}
                            MacMenuItem("Change cover…") {}
                            MacMenuItem("Storage…") {}
                            MacMenuItem.divider
                            MacMenuItem("Delete album…") {}
                        },
                        highlighted: 0
                    )
                    .frame(width: 85.5, alignment: .trailing)
                    .offset(y: 141)
                }
            }
        }
    }

    private static func releaseLinesHeader(
        _ id: String,
        _ detail: AlbumDetail,
        height: CGFloat,
        actions: Bool
    ) -> ShotScene {
        component(id, width: 540, height: height) {
            if actions {
                MacAlbumHeader(
                    title: detail.album.title,
                    artist: detail.album.artistLine.text,
                    year: detail.album.year,
                    release: releaseDetailsRow().head,
                    detail: detail,
                    currentReleaseId: nil,
                    onSelectRelease: { _ in },
                    onPlay: {},
                    onShowDetails: {},
                    rating: detail.rating
                ) {
                    MacMenuItem("Edit…") {}
                }
                .frame(width: 540, alignment: .leading)
            }
            else {
                MacAlbumHeader(
                    title: detail.album.title,
                    artist: detail.album.artistLine.text,
                    year: detail.album.year
                )
                .frame(width: 540, alignment: .leading)
            }
        }
    }
}
