import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacReleaseGroup`: the album over its one pressing, picked, and over
    /// three, the last in the library, alone and with the Discogs data notice
    /// under them.
    public static let macReleaseGroupScenes: [ShotScene] = [
        releaseGroupScene(
            "mac.component.release-group.one-pressing",
            lowTideHoursGroup(pressings: [
                cdPressing(
                    chosen: true,
                    barcode: nil,
                    agreements: agreements()
                )
            ]),
            height: 150
        ),
        releaseGroupScene(
            "mac.component.release-group.several-pressings",
            lowTideHoursGroup(pressings: severalPressings()),
            height: 270
        ),
        releaseGroupScene(
            "mac.component.release-group.data-from-discogs",
            lowTideHoursGroup(
                pressings: severalPressings(),
                discogsPage: PreviewData.web(
                    "https://www.discogs.com/master/component-low-tide-hours"
                )
            ),
            height: 290
        ),
    ]

    /// The 1992 CD, Europe's pressing of it and the 2014 LP reissue.
    private static func severalPressings() -> [BridgePressing] {
        [
            cdPressing(barcode: nil, agreements: agreements()),
            europeanCdPressing(),
            lpReissuePressing(),
        ]
    }

    /// The 1992 CD as Europe's pressing, which the folder's catalog number
    /// agrees with.
    private static func europeanCdPressing() -> BridgePressing {
        pressing(
            releaseId: "hr-1042-eu",
            year: 1992,
            catalog: "HR-1042",
            facts: PreviewData.pressingFacts(
                region: .europe,
                media: PreviewData.media(.cd),
                discogsDetails: [.clubEdition]
            ),
            sources: [.musicBrainz, .discogs],
            agreements: BridgeAgreements(
                discId: false,
                barcode: true,
                catalog: false,
                label: false,
                year: false,
                country: false,
                notes: nil
            )
        )
    }

    /// The 2014 LP reissue, which the library holds.
    private static func lpReissuePressing() -> BridgePressing {
        pressing(
            releaseId: "hrlp-1042",
            year: 2014,
            catalog: "HRLP-1042",
            facts: PreviewData.pressingFacts(
                media: PreviewData.media(.vinyl),
                discogsDetails: [.reissue]
            ),
            sources: [.musicBrainz, .discogs],
            inLibrary: true
        )
    }

    private static func releaseGroupScene(
        _ id: String,
        _ group: ReleaseGroup,
        height: CGFloat
    ) -> ShotScene {
        component(
            id,
            width: 842,
            height: height,
            images: coverGalleryImages()
        ) {
            MacPressingTable(kinds: [.discId, .barcode]) {
                MacReleaseGroup(
                    group: group,
                    isImporting: false,
                    onSelect: { _ in }
                )
            }
            .frame(width: 900, alignment: .leading)
            // The preview's table is 900 points wide in a 842 point cell, which
            // cuts it at the cell's edge.
            .frame(width: 842, alignment: .leading)
            .clipped()
        }
    }
}
