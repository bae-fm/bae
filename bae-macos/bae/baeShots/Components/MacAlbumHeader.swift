import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `MacAlbumHeader` at rest, over two releases, on another Mac's disk with and
    /// without its help tag,
    /// rated, rated under the Heart and None systems, with its menu open,
    /// with Detail at More, and with no year.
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
            "mac.component.album-header.release-lines",
            panelDetail(),
            height: 280,
            albumHeadDetail: .more
        ),
        albumHeader(
            "mac.component.album-header.no-year",
            panelDetail(year: nil)
        ),
        // The head the Details sheet draws: with the release's lines and no
        // buttons.
        detailsHead("mac.component.album-header.details-head", panelDetail()),
    ]

    private static func albumHeader(
        _ id: String,
        _ detail: AlbumDetail,
        height: CGFloat = 250,
        optionsOpen: Bool = false,
        showsUnplayableHelp: Bool = false,
        albumHeadDetail: BridgeAlbumHeadDetail = .less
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
            .environment(
                PreviewData.makeConfigStore(
                    libraryFullWidth: false,
                    albumHeadDetail: albumHeadDetail
                )
            )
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

    private static func detailsHead(_ id: String, _ detail: AlbumDetail)
        -> ShotScene
    {
        component(id, width: 540, height: 150) {
            MacAlbumHeader(
                title: detail.album.title,
                artist: detail.album.artistLine.text,
                year: detail.album.year,
                release: releaseDetailsRow().head
            )
            .frame(width: 540, alignment: .leading)
        }
    }
}
