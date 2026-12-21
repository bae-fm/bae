import BaeKit
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macReleaseFieldsScenes: [ShotScene] = [
        releaseFieldsScene(
            "mac.component.release-fields.filled",
            release(
                pressing: pressing(
                    barcode: "0 41234 56789 2",
                    packaging: .jewelCase,
                    details: [.remastered]
                )
            )
        ),
        releaseFieldsScene(
            "mac.component.release-fields.several-details",
            release(
                pressing: pressing(
                    barcode: "0 41234 56789 2",
                    packaging: .jewelCase,
                    details: [.remastered, .limitedEdition]
                )
            )
        ),
        releaseFieldsScene(
            "mac.component.release-fields.partly-filled",
            release(pressing: pressing())
        ),
        releaseFieldsScene(
            "mac.component.release-fields.long-values",
            release(
                pressing: pressing(
                    label: "Harbor Records and the Northern Sound Company",
                    catalog: "HR-1042-2-REISSUE-DELUXE",
                    barcode: "0 41234 56789 2",
                    packaging: .jewelCase,
                    details: [.limitedEdition, .reissue, .remastered]
                )
            )
        ),
        releaseFieldsScene("mac.component.release-fields.empty", blankEdit()),
        releaseFieldsScene(
            "mac.component.release-fields.country-menu-open",
            release(
                pressing: pressing(
                    barcode: "0 41234 56789 2",
                    packaging: .jewelCase,
                    details: [.remastered]
                )
            ),
            countryMenuOpen: true
        ),
        releaseFieldsScene(
            "mac.component.release-fields.off",
            release(
                pressing: pressing(
                    barcode: "0 41234 56789 2",
                    packaging: .jewelCase,
                    details: [.remastered]
                )
            ),
            off: true
        ),
    ]

    /// The release Low Tide Hours by Mara Quill with the pressing `pressing`.
    private static func release(
        pressing: BridgeRawPressingEdit
    ) -> BridgeRawReleaseEdit {
        PreviewData.boardEdit(
            title: "Low Tide Hours",
            artist: "Mara Quill",
            year: "1992",
            pressing: pressing
        )
    }

    private static func releaseFieldsScene(
        _ id: String,
        _ values: BridgeRawReleaseEdit,
        off: Bool = false,
        countryMenuOpen: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: 560,
            height: 300
        ) {
            importStores(
                MacReleaseFields(
                    values: values,
                    pressingOffers: PreviewData.pressingOffers,
                    writer: ReleaseFieldWriter { _, _ in },
                    editingCommands: EditingCommitCommands()
                )
                .disabled(off)
                .frame(width: 560, alignment: .leading)
                .overlay(alignment: .topLeading) {
                    if countryMenuOpen {
                        // The Country menu under its button, a few of its
                        // countries under their heading, as the board draws
                        // it. The heading counts as a line of the menu.
                        MacMenuInPlace(
                            {
                                MacMenuItem(verbatim: "—") {}
                                MacMenuSection("Countries") {
                                    MacMenuItem(verbatim: "Canada") {}
                                    MacMenuItem(verbatim: "Japan") {}
                                    MacMenuItem(verbatim: "United Kingdom") {}
                                    MacMenuItem(
                                        verbatim: "United States",
                                        checked: true
                                    ) {}
                                }
                            },
                            highlighted: 5
                        )
                        .padding(.leading, 68.5)
                        .padding(.top, 175)
                    }
                }
            )
        }
    }
}
