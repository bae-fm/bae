import AppKit
import BaeKit
import SwiftUI

@testable import LibraryBrowse
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacCatalogMatches`: three artists a search found, the first
    /// picked.
    public static var macCatalogMatchesScenes: [ShotScene] {
        [
            component(
                "mac.component.catalog-matches.three-matches",
                width: 842,
                height: 170
            ) {
                MacCatalogMatches(
                    matches: [
                        catalogMatch(
                            "7d1c0e52",
                            "Juno Vale",
                            "Norwegian singer and pianist, born 1974"
                        ),
                        catalogMatch(
                            "3a9f21b0",
                            "Juno Vale",
                            "Drummer from Leeds"
                        ),
                        catalogMatch(
                            "c48e7d11",
                            "Juno Vale & the Low Hours",
                            "Band, 2012 to 2016"
                        ),
                    ],
                    preselectedId: "7d1c0e52",
                    pickedId: .constant(nil)
                )
                .frame(width: 440)
            }
        ]
    }

    /// A match of which the catalog says `says`.
    private static func catalogMatch(
        _ recordId: String,
        _ name: String,
        _ says: String
    ) -> BridgeCatalogArtistMatch {
        BridgeCatalogArtistMatch(
            recordId: recordId,
            name: name,
            says: .musicBrainz(
                disambiguation: says,
                kind: nil,
                country: nil,
                begin: nil,
                end: nil
            )
        )
    }
}
