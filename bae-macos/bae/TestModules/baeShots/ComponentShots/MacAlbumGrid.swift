import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import AlbumGrid
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeTestSupport

extension ShotScene {
    /// `MacAlbumGrid` over four albums, one row of four columns.
    public static let macAlbumGridScenes: [ShotScene] = {
        let images = coverStore()
        return [
            component(
                "mac.component.album-grid.default",
                width: 4 * 200 + 3 * ThemeSpace.page
                    + 2 * LibraryContentContainer.horizontalPadding,
                height: 330,
                images: images
            ) {
                MacAlbumGrid(
                    source: AlbumGridSource(
                        list: AlbumList.preview(albums: [
                            gridAlbum("Low Tide Hours", "Mara Quill", 1992),
                            gridAlbum(
                                "Paper Lanterns",
                                "The Cold Assassins",
                                1971
                            ),
                            gridAlbum("Glass Harbor", "Ines Varga Trio", 1959),
                            gridAlbum("Copper Sky", "Odile Fen", nil),
                        ]),
                        sortCriteria: []
                    ),
                    fullWidth: false,
                    selection: AlbumGridSelection(),
                    onPlay: { _ in },
                    onAddToQueue: { _ in },
                    onAddNext: { _ in },
                    onDeleteAlbum: { _ in },
                    expansionContent: .immediate { _ in EmptyView() }
                )
                .hostedAsMainContent()
                // The shot's art store goes in under the preview
                // environment, which sets a stub one that would hide it. The
                // grid's slots take both as the host installs them.
                .layerEnvironment { content in
                    content
                        .environment(images)
                        .albumDetailPreviewEnvironment()
                }
            }
        ]
    }()

    public static func gridAlbum(
        _ title: String,
        _ artist: String,
        _ year: Int32?
    ) -> BridgeAlbum {
        BridgeAlbum(
            id: title,
            title: title,
            year: year,
            isCompilation: false,
            artistLine: .named(artist),
            primaryReleaseId: title,
            cover: cover(title)
        )
    }
}
