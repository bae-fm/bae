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

    /// Find online with its run found: the identifiers' chips as the board
    /// draws them, and two catalog numbers offered behind "+2 more".
    public static let searchStateFoundBoard = searchState(
        identifyState: .found(
            run: identifyRunPressingBoard(
                catalogCandidates: Array(catalogCandidates.prefix(2))
            ),
            trackCount: 11,
            narrowedOutCount: 0,
            folderCheck: nil,
            offersSharedAlbum: false
        ),
        groups: [searchGroupExact],
        agreements: searchAgreementsExact,
        signals: settledSignals
    )

    /// Low Tide Hours with its US pressing offered and its European one set
    /// aside when `setAsideEurope`, and its US pressing the run's own pick
    /// being read when `usIsBeingRead`.
    static func pressingBoardGroup(
        setAsideEurope: Bool,
        usIsBeingRead: Bool = false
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
        let europe = lowTideHoursRunPressing(
            id: "run-cd-eu",
            year: 1992,
            catalog: "HR-1042",
            facts: pressingFacts(region: .europe, media: media(.cd))
        )
        return ReleaseGroup(
            bridge: try lowTideHoursRunGroup(
                pressings: [us],
                narrowedOut: setAsideEurope ? [europe] : []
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
        setAsideEurope: Bool,
        usIsBeingRead: Bool = false,
        narrowedOutCount: UInt32 = 0,
        folderCheck: BridgeFolderCheck? = nil
    ) throws -> ImportSearchState {
        searchState(
            identifyState: .found(
                run: identifyRunPressingBoard(),
                trackCount: 11,
                narrowedOutCount: narrowedOutCount,
                folderCheck: folderCheck,
                offersSharedAlbum: false
            ),
            groups: [
                try pressingBoardGroup(
                    setAsideEurope: setAsideEurope,
                    usIsBeingRead: usIsBeingRead
                )
            ],
            agreements: pressingBoardAgreements,
            signals: settledSignals
        )
    }
}
