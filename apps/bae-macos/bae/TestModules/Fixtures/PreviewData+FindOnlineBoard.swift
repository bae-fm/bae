import BaeKit
import FakeCore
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
            readingArtwork: false,
            artworkImage: nil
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
        readingArtwork: false,
        artworkImage: nil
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
                    facts: pressingFacts(region: .europe, media: media(.cd)),
                    agreements: pressingBoardAgreement(
                        discId: false,
                        barcode: true
                    )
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

    /// The run offers the US pressing, and the European one too while
    /// `offersEurope`, and sets aside `excluded`. While `usIsBeingRead`, the
    /// run reads its own pick of the US pressing.
    private static func pressingBoardGroup(
        excluded: [PressingBoardExclusion],
        usIsBeingRead: Bool,
        offersEurope: Bool
    ) throws -> ReleaseGroup {
        var us = lowTideHoursRunPressing(
            id: "run-cd-us",
            year: 1992,
            catalog: "HR-1042",
            facts: pressingFacts(country: "US", media: media(.cd)),
            agreements: pressingBoardAgreement(discId: true, barcode: true)
        )
        if usIsBeingRead {
            us.chosen = true
            us.pickBeingRead = true
        }
        return ReleaseGroup(
            bridge: try lowTideHoursRunGroup(
                pressings: offersEurope
                    ? [us, PressingBoardExclusion.europe.pressing] : [us],
                narrowedOut: excluded.map(\.pressing)
            ),
            reportingTo: BugReports(RecordingBugReporter())
        )
    }

    /// Which identifiers name one of the pressing boards' pressings.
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
            notes: nil
        )
    }

    /// The pane over the pressing boards' album. `catalogCandidates` are the
    /// catalog numbers the run reads off the folder.
    public static func searchStatePressingBoard(
        excluded: [PressingBoardExclusion] = [],
        usIsBeingRead: Bool = false,
        offersEurope: Bool = false,
        catalogCandidates: [BridgeCatalogCandidate] = [],
        folderCheck: BridgeFolderCheck? = nil,
        coverFailure: BridgeCoverFailure? = nil
    ) throws -> ImportSearchState {
        let group = try pressingBoardGroup(
            excluded: excluded,
            usIsBeingRead: usIsBeingRead,
            offersEurope: offersEurope
        )
        return searchState(
            identifyState: .found(
                run: identifyRunPressingBoard(
                    catalogCandidates: catalogCandidates
                ),
                trackCount: 11,
                narrowedOutCount: UInt32(
                    group.sections.reduce(0) { $0 + $1.narrowedOut.count }
                ),
                folderCheck: folderCheck,
                offersSharedAlbum: false,
                coverFailure: coverFailure
            ),
            groups: [group],
            signals: settledSignals
        )
    }

    /// Find online with its run found: the identifiers' chips as the board
    /// draws them, two catalog numbers offered behind "+2 more", and the
    /// US and European pressings.
    public static func searchStateFoundBoard() throws -> ImportSearchState {
        try searchStatePressingBoard(
            offersEurope: true,
            catalogCandidates: Array(catalogCandidates.prefix(2))
        )
    }
}
