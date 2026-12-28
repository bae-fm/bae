import BaeKit
import SwiftUI

@testable import LibraryBrowse
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacArtistAlbumGrid`, one shot for each row of its preview.
    public static var macArtistAlbumGridScenes: [ShotScene] {
        [
            component(
                "mac.component.artist-album-grid.three-albums",
                width: wideColumn,
                height: 250,
                images: coverStore()
            ) {
                let albums = [
                    artistAlbum("Low Tide Hours", 1992),
                    artistAlbum("Field Recordings", 1979),
                    artistAlbum("Northbound", 1974),
                ]
                let columns = MacArtistAlbumGrid.columns(in: wideColumn)
                MacArtistAlbumGrid(columns: columns) {
                    ForEach(albums, id: \.album.id) {
                        MacArtistAlbumSlot(
                            item: .album(album: $0),
                            columns: columns
                        )
                    }
                }
                .frame(width: wideColumn, alignment: .leading)
                .environment(UiStore())
            }
        ]
    }

    /// An album of the artist's page, which this Mac can play unless
    /// `unplayable`.
    static func artistAlbum(
        _ title: String,
        _ year: Int32,
        unplayable: Bool = false
    ) -> BridgeAlbumAppearance {
        BridgeAlbumAppearance(
            album: gridAlbum(title, "Mara Quill", year),
            primaryReleaseUnplayable: unplayable,
            displayArtistLine: nil
        )
    }
}
