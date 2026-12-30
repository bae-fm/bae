import BaeKit
import Foundation

@testable import MacServices
@testable import ReleaseEditing

/// The import boards of Low Tide Hours while Find online's run waits on a
/// lookup, after one failed, and after it found three releases.
extension PreviewData {
    /// How the run of Low Tide Hours stands.
    enum LowTideHoursLookup: Equatable {
        case searching
        case failed
        case found(LowTideHoursMatches)
    }

    /// The row's live state in the Found list: identifying while the run is
    /// out, a lookup error once one failed; none for another pane.
    static func lowTideHoursLookupLive(
        _ pane: FoundPane
    ) -> BridgeTriageListLiveState? {
        switch pane {
        case .lowTideHoursSearching:
            triageLive(boardDraftActions, identifying: .running)
        case .lowTideHoursBusy:
            triageLive(
                boardDraftActions,
                identifying: .running,
                status: .line(line: .musicBrainzBusy)
            )
        case .lowTideHoursLookupFailed:
            triageLive(
                boardDraftActions,
                badge: BridgeRowBadge(says: .lookupError, tone: .failure)
            )
        default:
            nil
        }
    }

    /// What the run has: the Disc ID and the barcode found releases, and the
    /// catalog number either still asks or found one too.
    private static func lowTideHoursLookupRun(
        _ lookup: LowTideHoursLookup
    ) -> BridgeIdentifyRun {
        let searching = lookup == .searching
        return BridgeIdentifyRun(
            providers: [.musicBrainz, .discogs],
            discId: .read(discs: [
                BridgeDiscIdRow(
                    discId: "v8n2Kq1Z…",
                    lookup: lowTideHoursDiscIdLookup(lookup),
                    chip: .init(look: .found, trailing: .nothing)
                )
            ]),
            barcode: .rows(rows: [
                BridgeSignalValueRow(
                    value: "0 41234 56789 2",
                    excluded: false,
                    chip: .init(
                        look: .found,
                        trailing: lowTideHoursBarcodeTrailing(lookup)
                    )
                )
            ]),
            catalog: .numbers(
                rows: [
                    BridgeSignalValueRow(
                        value: "HR-1042",
                        excluded: false,
                        chip: .init(
                            look: searching ? .on : .found,
                            trailing: searching ? .searching : .nothing
                        )
                    )
                ],
                candidates: lookup == .found(.longCatalog)
                    ? lowTideHoursCatalogCandidates : []
            ),
            isrc: lowTideHoursIsrc(lookup),
            search: lowTideHoursTitleSearch(lookup),
            foundKinds: searching
                ? [.discId, .barcode] : [.discId, .barcode, .catalog],
            readingArtwork: false,
            artworkImage: nil
        )
    }

    private static func lowTideHoursDiscIdLookup(
        _ lookup: LowTideHoursLookup
    ) -> BridgeLookupState {
        switch lookup {
        case .searching, .failed: .noMatch
        case .found: .found(count: 1)
        }
    }

    private static func lowTideHoursBarcodeTrailing(
        _ lookup: LowTideHoursLookup
    ) -> BridgeChipTrailing {
        switch lookup {
        case .searching: .searching
        case .failed: .failed(failure: .timeout)
        case .found: .nothing
        }
    }

    private static func lowTideHoursIsrc(
        _ lookup: LowTideHoursLookup
    ) -> BridgeIsrcStep {
        guard lookup == .found(.recordsDiffer) else { return .absent }
        return .read(
            isrcs: (1...10).map { String(format: "USHR192001%02d", $0) },
            lookup: .found(count: 1),
            chip: .init(look: .on, trailing: .nothing)
        )
    }

    /// A finished run searched by title too, except on the long catalog's
    /// board, which draws no title search.
    private static func lowTideHoursTitleSearch(
        _ lookup: LowTideHoursLookup
    ) -> BridgeSearchStep {
        switch lookup {
        case .searching, .failed, .found(.longCatalog):
            .notNeeded
        case .found:
            .searched(
                album: "Low Tide Hours",
                artist: "Mara Quill",
                chip: .init(look: .found, trailing: .nothing)
            )
        }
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

    static let lowTideHoursRunGroupId = "board-low-tide-hours-run"

    /// One of the run's pressings, by Harbor Records.
    static func lowTideHoursRunPressing(
        id: String,
        year: Int32,
        catalog: String,
        facts: BridgePressingFacts,
        inLibrary: Bool = false,
        agreements: BridgeAgreements? = nil
    ) -> BridgePressing {
        boardMusicBrainzPressing(
            boardMusicBrainzRecord(
                id: id,
                year: year,
                facts: facts,
                groupId: lowTideHoursRunGroupId
            ),
            label: "Harbor Records",
            catalog: catalog,
            inLibrary: inLibrary,
            agreements: agreements
        )
    }

    /// What the run found: the album on CD and on record, and its European
    /// CD too once the run is over. A finished run has the US pressing
    /// picked.
    private static func lowTideHoursLookupGroup(
        _ lookup: LowTideHoursLookup
    ) throws -> BridgeReleaseGroup {
        let agreements = lowTideHoursAgreements(lookup)
        var us = lowTideHoursRunPressing(
            id: "run-cd-us",
            year: 1992,
            catalog: "HR-1042",
            facts: pressingFacts(country: "US", media: media(.cd)),
            agreements: agreements["run-cd-us"]
        )
        if case .found = lookup {
            us.chosen = true
        }
        if lookup == .found(.recordsDiffer) {
            us.years = [
                BridgeYearStatement(year: 1992, catalogs: [.musicBrainz]),
                BridgeYearStatement(year: 1993, catalogs: [.discogs]),
            ]
        }
        var pressings = [us]
        if lookup != .searching {
            pressings.append(
                lowTideHoursRunPressing(
                    id: "run-cd-eu",
                    year: 1992,
                    catalog: "HR-1042",
                    facts: pressingFacts(region: .europe, media: media(.cd)),
                    agreements: agreements["run-cd-eu"]
                )
            )
        }
        pressings.append(
            lowTideHoursRunPressing(
                id: "run-vinyl",
                year: 2014,
                catalog: "HRLP-1042",
                facts: pressingFacts(
                    media: media(.vinyl),
                    discogsDetails: [.reissue]
                ),
                inLibrary: true
            )
        )
        return try lowTideHoursRunGroup(
            pressings: pressings,
            narrowedOut: [],
            discogsPage: lookup == .found(.recordsDiffer)
                ? PreviewData.web(
                    "https://www.discogs.com/release/board-low-tide-hours"
                )
                : nil,
            titles: lookup == .found(.recordsDiffer)
                ? ["Low Tide Hours", "Low Tide Hours (Remastered)"]
                : ["Low Tide Hours"]
        )
    }

    /// The run's album, Low Tide Hours, with its cover, offering `pressings`
    /// and setting `narrowedOut` aside. `discogsPage` is the page the album's
    /// Discogs data notice opens, or `nil` for no notice.
    static func lowTideHoursRunGroup(
        pressings: [BridgePressing],
        narrowedOut: [BridgePressing],
        discogsPage: URL? = nil,
        titles: [String] = ["Low Tide Hours"]
    ) throws -> BridgeReleaseGroup {
        BridgeReleaseGroup(
            id: lowTideHoursRunGroupId,
            titles: titles,
            artists: [.named("Mara Quill")],
            // The catalog serves the cover as a file the scene's image store
            // reads, so the card draws it as the board does.
            coverArt: BridgeRemoteCover(
                image: try catalogCover(named: "Low Tide Hours"),
                sourceName: "Cover Art Archive",
                label: .lead(releaseGroup: true, pictureType: .front)
            ),
            sources: [
                BridgeReleaseGroupSource(
                    source: .musicBrainz,
                    groupUrl:
                        PreviewData.web(
                            "https://musicbrainz.org/release-group/\(lowTideHoursRunGroupId)"
                        ),
                    albumLinksUnread: false
                )
            ],
            sections: [
                BridgePressingSection(
                    album: nil,
                    pressings: pressings,
                    narrowedOut: narrowedOut,
                    offersRows: !pressings.isEmpty,
                    discogsPage: discogsPage,
                    discogsPageWithNarrowedOut: discogsPage
                )
            ],
            offersRows: !pressings.isEmpty
        )
    }

    /// What identification has for Low Tide Hours.
    static func lowTideHoursLookupRuntime(
        _ lookup: LowTideHoursLookup,
        musicbrainzBusy: Bool = false
    ) throws -> CandidateIdentifyRead {
        let run = lowTideHoursLookupRun(lookup)
        let group = try lowTideHoursLookupGroup(lookup)
        let state: BridgeIdentifyState =
            switch lookup {
            case .searching:
                .triangulating(run: run, narrowedOutCount: 0)
            case .failed:
                .failed(
                    run: run,
                    failureLines: nil,
                    narrowedOutCount: 0,
                    offersSharedAlbum: false
                )
            case .found:
                .found(
                    run: run,
                    trackCount: 5,
                    narrowedOutCount: 0,
                    folderCheck: nil,
                    offersSharedAlbum: false,
                    coverFailure: nil
                )
            }
        return CandidateIdentifyRead.delivered(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .state(state: state),
                hasGroups: true,
                musicbrainzBusy: musicbrainzBusy
            ),
            cards: BridgeCandidateCards(groups: [group])
        )
    }

    /// Which identifiers name each pressing, the dots of the table, and the
    /// notes the folder names the US pressing by where its records differ.
    private static func lowTideHoursAgreements(
        _ lookup: LowTideHoursLookup
    ) -> [String: BridgeAgreements] {
        func named(
            discId: Bool = false,
            barcode: Bool = false,
            catalog: Bool = false,
            notes: [BridgeTextStatement]? = nil
        ) -> BridgeAgreements {
            BridgeAgreements(
                discId: discId,
                barcode: barcode,
                catalog: catalog,
                label: false,
                year: false,
                country: false,
                notes: notes
            )
        }
        switch lookup {
        case .searching:
            return ["run-cd-us": named(discId: true, barcode: true)]
        case .failed, .found:
            return [
                "run-cd-us": named(
                    discId: true,
                    barcode: true,
                    catalog: true,
                    notes: lowTideHoursNotes(lookup)
                ),
                "run-cd-eu": named(catalog: true),
            ]
        }
    }

    private static func lowTideHoursNotes(
        _ lookup: LowTideHoursLookup
    ) -> [BridgeTextStatement]? {
        guard lookup == .found(.recordsDiffer) else { return nil }
        return [
            BridgeTextStatement(
                text: "first pressing",
                catalogs: [.musicBrainz]
            ),
            BridgeTextStatement(text: "club edition", catalogs: [.discogs]),
        ]
    }
}
