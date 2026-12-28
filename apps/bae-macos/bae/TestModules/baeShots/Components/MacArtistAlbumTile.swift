import BaeKit
import SwiftUI

@testable import LibraryBrowse
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacArtistAlbumTile`, one shot for each row of its preview.
    public static let macArtistAlbumTileScenes: [ShotScene] = [
        artistAlbumTileScene("mac.component.artist-album-tile.default"),
        artistAlbumTileScene(
            "mac.component.artist-album-tile.unplayable",
            firstUnplayable: true
        ),
        artistAlbumTileScene(
            "mac.component.artist-album-tile.not-in-the-library",
            firstLacked: true
        ),
    ]

    /// The preview's wide cell, which its grid fills with five columns of at
    /// least 140 pt, the group space apart.
    private static let gridWidth: CGFloat = 842
    private static let tileWidth = (gridWidth - 4 * ThemeSpace.group) / 5

    private static func artistAlbumTileScene(
        _ id: String,
        firstUnplayable: Bool = false,
        firstLacked: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: gridWidth,
            height: 202,
            images: coverStore()
        ) {
            HStack(alignment: .top, spacing: ThemeSpace.group) {
                if firstLacked {
                    lackedAlbumCard("Low Tide Hours", 1992)
                }
                else {
                    artistAlbumCard(
                        "Low Tide Hours",
                        1992,
                        unplayable: firstUnplayable
                    )
                }
                artistAlbumCard("Field Recordings", 1979)
                artistAlbumCard("Northbound", 1974)
            }
        }
    }

    private static func lackedAlbumCard(_ title: String, _ year: UInt32)
        -> some View
    {
        MacArtistAlbumTile(
            lacked: BridgeLackedItem(
                id: title,
                title: title,
                year: year,
                credit: nil,
                coverUrl: title
            ),
            credited: false,
            coverDecodeSide: tileWidth,
            onTap: {}
        )
        .frame(width: tileWidth)
    }

    private static func artistAlbumCard(
        _ title: String,
        _ year: Int32,
        unplayable: Bool = false
    ) -> some View {
        MacArtistAlbumTile(
            entry: artistAlbum(title, year, unplayable: unplayable),
            coverDecodeSide: tileWidth,
            onTap: {}
        )
        .frame(width: tileWidth)
    }
}
