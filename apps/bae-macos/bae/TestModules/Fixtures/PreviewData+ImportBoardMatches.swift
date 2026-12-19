import BaeKit
import Foundation

@testable import MacServices
@testable import ReleaseEditing

/// The import boards of Low Tide Hours after Find online's run found three
/// releases.
extension PreviewData {
    /// What identification found for Low Tide Hours.
    static func lowTideHoursMatchesRuntime(
        _ matches: LowTideHoursMatches
    ) throws -> CandidateIdentifyRead {
        CandidateIdentifyRead(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .state(
                    state: .found(
                        run: lowTideHoursMatchesRun(matches),
                        trackCount: 5,
                        narrowedOutCount: 0,
                        folderCheck: nil,
                        offersSharedAlbum: false
                    )
                ),
                hasGroups: true
            ),
            cards: BridgeCandidateCards(
                groups: [try lowTideHoursMatchesGroup(matches)],
                agreements: lowTideHoursMatchesAgreements(matches)
            ),
            search: searchRead()
        )
    }

    /// The finished run: the Disc ID, the barcode and the catalog number
    /// each found releases.
    private static func lowTideHoursMatchesRun(
        _ matches: LowTideHoursMatches
    ) -> BridgeIdentifyRun {
        let found = BridgeChipState(look: .found, trailing: .nothing)
        let candidates =
            matches == .longCatalog ? lowTideHoursCatalogCandidates : []
        let isrc: BridgeIsrcStep =
            matches == .recordsDiffer
            ? .read(
                isrcs: (1...10).map { String(format: "USHR192001%02d", $0) },
                lookup: .found(count: 1),
                chip: .init(look: .on, trailing: .nothing)
            ) : .absent
        return BridgeIdentifyRun(
            providers: [.musicBrainz, .discogs],
            discId: .read(discs: [
                BridgeDiscIdRow(
                    discId: "v8n2Kq1Z…",
                    lookup: .found(count: 1),
                    chip: found
                )
            ]),
            barcode: .rows(rows: [
                BridgeSignalValueRow(
                    value: "0 41234 56789 2",
                    excluded: false,
                    chip: found
                )
            ]),
            catalog: .numbers(
                rows: [
                    BridgeSignalValueRow(
                        value: "HR-1042",
                        excluded: false,
                        chip: found
                    )
                ],
                candidates: candidates
            ),
            isrc: isrc,
            // The long catalog's board draws no title search.
            search: matches == .longCatalog
                ? .notNeeded
                : .searched(
                    album: "Low Tide Hours",
                    artist: "Mara Quill",
                    chip: found
                ),
            foundKinds: [.discId, .barcode, .catalog],
            readingArtwork: false
        )
    }

    /// The numbers the folder's text offers that no release confirms.
    private static let lowTideHoursCatalogCandidates =
        [
            "HR-1042-2", "HRCD 1042", "VICP-60012", "HR 1042-1", "LC 6006",
            "BN-4055", "TOCJ-4055", "CDP7.46336", "WPCR-80001", "SRCS 6512",
            "ESCA-7701", "MCD 11600", "AMCY-2210", "VICP-60011", "PHCR-1801",
            "UICY-9150", "TOCP-50820", "SICP-1046", "COCB-53014",
            "POCP-2410", "BVCP 21011", "MVCZ-10024", "KICP-1192",
            "XQAM-1015", "SD 19244-2", "Z1 12345", "MD6-233",
            "RTRADCD 412", "WIGCD 101", "GEFD-24425",
        ]
        .map { BridgeCatalogCandidate(value: $0) }

    /// The album in its two CD pressings and its record, the US pressing
    /// picked.
    private static func lowTideHoursMatchesGroup(
        _ matches: LowTideHoursMatches
    ) throws -> BridgeReleaseGroup {
        var us = lowTideHoursRunPressing(
            id: "run-cd-us",
            year: 1992,
            catalog: "HR-1042",
            facts: pressingFacts(country: "US", media: media(.cd))
        )
        us.chosen = true
        if matches == .recordsDiffer {
            us.years = [
                BridgeYearStatement(year: 1992, catalogs: [.musicBrainz]),
                BridgeYearStatement(year: 1993, catalogs: [.discogs]),
            ]
        }
        let pressings = [
            us,
            lowTideHoursRunPressing(
                id: "run-cd-eu",
                year: 1992,
                catalog: "HR-1042",
                facts: pressingFacts(region: .europe, media: media(.cd))
            ),
            lowTideHoursRunPressing(
                id: "run-vinyl",
                year: 2014,
                catalog: "HRLP-1042",
                facts: pressingFacts(
                    media: media(.vinyl),
                    discogsDetails: [.reissue]
                ),
                inLibrary: true
            ),
        ]
        return try lowTideHoursRunGroup(
            pressings: pressings,
            narrowedOut: [],
            titles: matches == .recordsDiffer
                ? ["Low Tide Hours", "Low Tide Hours (Remastered)"]
                : ["Low Tide Hours"]
        )
    }

    /// Which identifiers name each pressing, and the notes the folder names
    /// the US pressing by where its records differ.
    private static func lowTideHoursMatchesAgreements(
        _ matches: LowTideHoursMatches
    ) -> [String: BridgeAgreements] {
        let notes =
            matches == .recordsDiffer
            ? [
                BridgeTextStatement(
                    text: "first pressing",
                    catalogs: [.musicBrainz]
                ),
                BridgeTextStatement(
                    text: "club edition",
                    catalogs: [.discogs]
                ),
            ] : []
        return [
            "run-cd-us": BridgeAgreements(
                discId: true,
                barcode: true,
                catalog: true,
                label: false,
                year: false,
                country: false,
                notes: notes
            ),
            "run-cd-eu": BridgeAgreements(
                discId: false,
                barcode: false,
                catalog: true,
                label: false,
                year: false,
                country: false,
                notes: []
            ),
        ]
    }
}
