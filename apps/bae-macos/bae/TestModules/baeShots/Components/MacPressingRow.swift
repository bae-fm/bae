import BaeKit
import FakeCore
import SwiftUI
import baeTestSupport

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macPressingRowScenes: [ShotScene] = [
        pressingRowScene("mac.component.pressing-row.plain", clubCdPressing()),
        pressingRowScene(
            "mac.component.pressing-row.matches",
            clubCdPressing(agreements: agreements())
        ),
        pressingRowScene(
            "mac.component.pressing-row.selected",
            clubCdPressing(chosen: true)
        ),
        pressingRowScene(
            "mac.component.pressing-row.in-library",
            clubCdPressing(inLibrary: true)
        ),
        pressingRowScene(
            "mac.component.pressing-row.records-differ",
            differingPressing()
        ),
        pressingRowScene(
            "mac.component.pressing-row.notes",
            clubCdPressing(
                agreements: agreesInNothing(
                    notes: [
                        BridgeTextStatement(
                            text: "first pressing",
                            catalogs: []
                        )
                    ]
                )
            )
        ),
        pressingRowScene(
            "mac.component.pressing-row.year-unknown",
            pressing(
                releaseId: "hrlp-1042",
                year: nil,
                catalog: "HR-1042",
                facts: PreviewData.pressingFacts(
                    country: "US",
                    media: PreviewData.media(.cd),
                    discogsDetails: [.clubEdition]
                ),
                sources: [.musicBrainz, .discogs],
                barcode: sampleBarcode
            )
        ),
        pressingRowScene(
            "mac.component.pressing-row.reading-from-a-catalog",
            clubCdPressing(chosen: true),
            loading: .followed(
                FixedCatalogApply(step: .readingRelease(catalog: .discogs))
            ),
            height: 76
        ),
        pressingRowScene(
            "mac.component.pressing-row.musicbrainz-busy",
            clubCdPressing(chosen: true),
            loading: .followed(FixedCatalogApply(step: .musicBrainzBusy)),
            height: 76
        ),
        pressingRowScene(
            "mac.component.pressing-row.reading-in-full",
            clubCdPressing(chosen: true),
            loading: .unattended,
            height: 76
        ),
    ]

    /// The 1992 CD as a club edition.
    private static func clubCdPressing(
        chosen: Bool = false,
        inLibrary: Bool = false,
        agreements: BridgeAgreements? = nil
    ) -> BridgePressing {
        cdPressing(
            chosen: chosen,
            inLibrary: inLibrary,
            details: [.clubEdition],
            agreements: agreements
        )
    }

    /// The same CD where MusicBrainz and Discogs state its year and notes
    /// differently, and both state the one country.
    private static func differingPressing() -> BridgePressing {
        let cd = PreviewData.pressingFacts(
            country: "US",
            media: PreviewData.media(.cd),
            discogsDetails: [.clubEdition]
        )
        return BridgePressing(
            releases: [
                record(
                    .musicBrainz,
                    releaseId: "hr-1042",
                    year: 1992,
                    facts: cd,
                    barcode: "0 41234 56789 2"
                ),
                record(
                    .discogs,
                    releaseId: "hr-1042",
                    year: 1993,
                    facts: cd,
                    barcode: "0 41234 56789 2"
                ),
            ],
            labels: [
                BridgeStatedLabelLine(
                    names: ["Harbor Records"],
                    catalogNumbers: [
                        BridgeTextStatement(text: "HR-1042", catalogs: [])
                    ]
                )
            ],
            years: [
                BridgeYearStatement(year: 1992, catalogs: [.musicBrainz]),
                BridgeYearStatement(year: 1993, catalogs: [.discogs]),
            ],
            documentFailure: nil,
            pick: pick("hr-1042", .musicBrainz),
            areas: [
                BridgeTermsStatement(
                    terms: bridgeEditionTerms(
                        year: nil,
                        labels: [],
                        area: cd.area
                    ),
                    catalogs: []
                )
            ],
            media: [
                BridgeTermsStatement(
                    terms: bridgeMediaTerms(media: cd.media),
                    catalogs: []
                )
            ],
            details: bridgePressingDetails(facts: cd),
            chosen: false,
            pickBeingRead: false,
            inLibrary: false,
            agreements: nil
        )
    }

    @ViewBuilder
    private static func pressingRow(
        _ bridge: BridgePressing,
        loading: PickReading? = nil
    ) -> some View {
        if let pressing = Pressing(
            bridge: bridge,
            reportingTo: .recording()
        ) {
            MacPressingTable(kinds: PressingKind.allCases) {
                MacPressingRow(
                    pressing: pressing,
                    isImporting: false,
                    isSelected: bridge.chosen,
                    loading: loading,
                    onSelect: { _ in }
                )
            }
        }
    }

    private static func pressingRowScene(
        _ id: String,
        _ bridge: BridgePressing,
        loading: PickReading? = nil,
        height: CGFloat = 52
    ) -> ShotScene {
        component(
            id,
            width: 842,
            height: height
        ) {
            pressingRow(bridge, loading: loading)
                .frame(width: 900, alignment: .leading)
                // The preview's table is 900 points wide in a 842 point cell, which
                // cuts it at the cell's edge.
                .frame(width: 842, alignment: .leading)
                .clipped()
        }
    }
}
