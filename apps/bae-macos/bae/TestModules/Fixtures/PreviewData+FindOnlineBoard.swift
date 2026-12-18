import BaeKit
import Foundation

@testable import MacServices
@testable import ReleaseEditing

/// The states of the Find online component's boards that draw one album's
/// pressings: Low Tide Hours, found by its Disc ID and barcode, with the
/// title search's chip beside them.
extension PreviewData {
    /// The run the pressing boards draw: the Disc ID and the barcode asked,
    /// no ISRC, no catalog number to offer, and the title search's chip.
    static func identifyRunPressingBoard(
        catalogCandidates candidates: [BridgeCatalogCandidate] = []
    ) -> BridgeIdentifyRun {
        BridgeIdentifyRun(
            providers: [.musicBrainz, .discogs],
            discId: .read(discs: [
                BridgeDiscIdRow(
                    discId: "Xx0Yy1Zz2Aa3Bb4Cc5Dd6Ee7-",
                    lookup: .found(count: 1),
                    chip: .init(look: .on, trailing: .nothing)
                )
            ]),
            barcode: .rows(
                rows: [
                    BridgeSignalValueRow(
                        value: "0123456789012",
                        excluded: false,
                        chip: .init(look: .on, trailing: .nothing)
                    )
                ]
            ),
            catalog: .numbers(rows: [], candidates: candidates),
            isrc: .absent,
            search: .searched(
                album: "Album Title One",
                artist: "Artist Name",
                chip: .init(look: .on, trailing: .nothing)
            ),
            foundKinds: [.discId, .barcode],
            readingArtwork: false
        )
    }

    /// The run after nothing answered, as the failure boards draw it: no
    /// Disc ID, barcode or catalog number to show, and the title search's chip.
    public static let identifyRunFailureBoard = BridgeIdentifyRun(
        providers: [.musicBrainz, .discogs],
        discId: .absent,
        barcode: .absent,
        catalog: .numbers(rows: [], candidates: []),
        isrc: .absent,
        search: .searched(
            album: "Album Title One",
            artist: "Artist Name",
            chip: .init(look: .on, trailing: .nothing)
        ),
        foundKinds: [],
        readingArtwork: false
    )

    /// A pressing the board's run can set aside.
    public enum PressingBoardExclusion {
        case europe
        case japan
        case vinylReissue

        fileprivate var pressing: BridgePressing {
            switch self {
            case .europe:
                lowTideHoursRunPressing(
                    id: "run-cd-eu",
                    year: 1992,
                    catalog: "HR-1042",
                    facts: pressingFacts(region: .europe, media: media(.cd))
                )
            case .japan:
                lowTideHoursRunPressing(
                    id: "run-cd-jp",
                    year: 1992,
                    catalog: "HRJ-1042",
                    facts: pressingFacts(country: "JP", media: media(.cd))
                )
            case .vinylReissue:
                lowTideHoursRunPressing(
                    id: "run-vinyl",
                    year: 2014,
                    catalog: "HRLP-1042",
                    facts: pressingFacts(
                        media: media(.vinyl),
                        discogsDetails: [.reissue]
                    )
                )
            }
        }
    }

    /// The run offers the US pressing and sets aside `excluded`. While
    /// `usIsBeingRead`, the run reads its own pick of the US pressing.
    private static func pressingBoardGroup(
        excluded: [PressingBoardExclusion],
        usIsBeingRead: Bool
    ) throws -> ReleaseGroup {
        var us = lowTideHoursRunPressing(
            id: "run-cd-us",
            year: 1992,
            catalog: "HR-1042",
            facts: pressingFacts(country: "US", media: media(.cd))
        )
        if usIsBeingRead {
            us.chosen = true
            us.pickBeingRead = true
        }
        return ReleaseGroup(
            bridge: try lowTideHoursRunGroup(
                pressings: [us],
                narrowedOut: excluded.map(\.pressing)
            )
        )
    }

    /// Which identifiers name each of the pressing boards' pressings.
    static let pressingBoardAgreements: [String: BridgeAgreements] = [
        "run-cd-us": pressingBoardAgreement(discId: true, barcode: true),
        "run-cd-eu": pressingBoardAgreement(discId: false, barcode: true),
    ]

    private static func pressingBoardAgreement(
        discId: Bool,
        barcode: Bool
    ) -> BridgeAgreements {
        BridgeAgreements(
            discId: discId,
            barcode: barcode,
            catalog: false,
            label: false,
            year: false,
            country: false,
            notes: []
        )
    }

    /// The pane over the pressing boards' album.
    public static func searchStatePressingBoard(
        excluded: [PressingBoardExclusion] = [],
        usIsBeingRead: Bool = false,
        folderCheck: BridgeFolderCheck? = nil
    ) throws -> ImportSearchState {
        let group = try pressingBoardGroup(
            excluded: excluded,
            usIsBeingRead: usIsBeingRead
        )
        return searchState(
            identifyState: .found(
                run: identifyRunPressingBoard(),
                trackCount: 11,
                narrowedOutCount: UInt32(
                    group.sections.reduce(0) { $0 + $1.narrowedOut.count }
                ),
                folderCheck: folderCheck,
                offersSharedAlbum: false
            ),
            groups: [group],
            agreements: pressingBoardAgreements,
            signals: settledSignals
        )
    }

    /// Find online with its run found: the identifiers' chips as the board
    /// draws them, two catalog numbers offered behind "+2 more", and the
    /// US and European pressings.
    public static func searchStateFoundBoard() throws -> ImportSearchState {
        let group = ReleaseGroup(
            bridge: try lowTideHoursRunGroup(
                pressings: [
                    lowTideHoursRunPressing(
                        id: "run-cd-us",
                        year: 1992,
                        catalog: "HR-1042",
                        facts: pressingFacts(country: "US", media: media(.cd))
                    ),
                    PressingBoardExclusion.europe.pressing,
                ],
                narrowedOut: []
            )
        )
        return searchState(
            identifyState: .found(
                run: identifyRunPressingBoard(
                    catalogCandidates: Array(catalogCandidates.prefix(2))
                ),
                trackCount: 11,
                narrowedOutCount: 0,
                folderCheck: nil,
                offersSharedAlbum: false
            ),
            groups: [group],
            agreements: pressingBoardAgreements,
            signals: settledSignals
        )
    }
}
