import BaeKit
import Foundation

@testable import bae

/// The states of the Find online component's boards that draw one album's
/// pressings: Low Tide Hours, found by its Disc ID and barcode, with the
/// title search's chip beside them.
extension PreviewData {
    /// The run the pressing boards draw: the Disc ID and the barcode asked,
    /// no ISRC, no catalog number to offer, and the title search's chip.
    static let identifyRunPressingBoard = BridgeIdentifyRun(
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
        catalog: .numbers(rows: [], candidates: []),
        isrc: .absent,
        search: .searched(
            album: "Album Title One",
            artist: "Artist Name",
            chip: .init(look: .on, trailing: .nothing)
        ),
        foundKinds: [.discId, .barcode],
        readingArtwork: false
    )

    private static let pressingBoardGroupId = "board-low-tide-hours-pressings"

    private static func pressingBoardPressing(
        id: String,
        facts: BridgePressingFacts
    ) -> BridgePressing {
        boardMusicBrainzPressing(
            boardMusicBrainzRecord(
                id: id,
                year: 1992,
                facts: facts,
                groupId: pressingBoardGroupId
            ),
            label: "Harbor Records",
            catalog: "HR-1042"
        )
    }

    /// Low Tide Hours with its US pressing offered and its European one set
    /// aside when `setAsideEurope`, and its US pressing the run's own pick
    /// being read when `usIsBeingRead`.
    static func pressingBoardGroup(
        setAsideEurope: Bool,
        usIsBeingRead: Bool = false
    ) throws -> ReleaseGroup {
        var us = pressingBoardPressing(
            id: "board-cd-us",
            facts: pressingFacts(country: "US", media: media(.cd))
        )
        if usIsBeingRead {
            us.chosen = true
            us.pickBeingRead = true
        }
        let europe = pressingBoardPressing(
            id: "board-cd-eu",
            facts: pressingFacts(region: .europe, media: media(.cd))
        )
        return ReleaseGroup(
            bridge: BridgeReleaseGroup(
                id: pressingBoardGroupId,
                titles: ["Low Tide Hours"],
                artists: [.named("Mara Quill")],
                coverArt: BridgeRemoteCover(
                    coverChoice: try catalogCover(named: "Low Tide Hours"),
                    sourceName: "Cover Art Archive",
                    label: .lead(releaseGroup: true, pictureType: .front)
                ),
                sources: [
                    BridgeReleaseGroupSource(
                        source: .musicBrainz,
                        groupUrl: PreviewData.web(
                            "https://musicbrainz.org/release-group/\(pressingBoardGroupId)"
                        ),
                        albumLinksUnread: false
                    )
                ],
                sections: [
                    BridgePressingSection(
                        album: nil,
                        pressings: [us],
                        narrowedOut: setAsideEurope ? [europe] : []
                    )
                ]
            )
        )
    }

    /// Which identifiers name each of the pressing boards' pressings.
    static let pressingBoardAgreements: [String: BridgeAgreements] = [
        "board-cd-us": pressingBoardAgreement(discId: true, barcode: true),
        "board-cd-eu": pressingBoardAgreement(discId: false, barcode: true),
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
    static func searchStatePressingBoard(
        setAsideEurope: Bool,
        usIsBeingRead: Bool = false,
        narrowedOutCount: UInt32 = 0,
        folderCheck: BridgeFolderCheck? = nil
    ) throws -> ImportSearchState {
        searchState(
            identifyState: .found(
                run: identifyRunPressingBoard,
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
