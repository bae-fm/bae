import BaeKit
import Foundation

@testable import MacServices

/// One `BridgeIdentifyRun` per shape the identifier band draws.
extension PreviewData {
    /// In flight: the Disc ID matched, the first barcode is half
    /// answered, and the second is left out.
    static let identifyRunInFlight = BridgeIdentifyRun(
        providers: [.musicBrainz, .discogs],
        discId: .read(discs: [
            BridgeDiscIdRow(
                discId: "Xx0Yy1Zz2Aa3Bb4Cc5Dd6Ee7-",
                lookup: .found(count: 1),
                chip: .init(look: .found, trailing: .nothing)
            )
        ]),
        barcode: .rows(
            rows: [
                BridgeSignalValueRow(
                    value: "0123456789012",
                    excluded: false,
                    chip: .init(look: .found, trailing: .searching)
                ),
                BridgeSignalValueRow(
                    value: "9999999999999",
                    excluded: true,
                    chip: .init(look: .off, trailing: .nothing)
                ),
            ]
        ),
        catalog: .numbers(
            rows: [],
            candidates: catalogCandidates
        ),
        isrc: .read(
            isrcs: ["XX0000000001", "XX0000000002"],
            lookup: .found(count: 1),
            chip: .init(look: .found, trailing: .nothing)
        ),
        search: .notNeeded,
        foundKinds: [.discId, .barcode],
        readingArtwork: false,
        artworkImage: nil
    )

    /// Just started, with the artwork still being read.
    static let identifyRunStarting = BridgeIdentifyRun(
        providers: [.musicBrainz, .discogs],
        discId: .reading,
        barcode: .rows(rows: []),
        catalog: .numbers(rows: [], candidates: []),
        isrc: .absent,
        search: .notNeeded,
        foundKinds: [],
        readingArtwork: true,
        artworkImage: BridgeArtworkImageNumber(position: 3, total: 9)
    )

    /// Discogs failed the first barcode while other lookups carry on.
    static let identifyRunProviderFailed = BridgeIdentifyRun(
        providers: [.musicBrainz, .discogs],
        discId: .absent,
        barcode: .rows(
            rows: [
                BridgeSignalValueRow(
                    value: "5051961234567",
                    excluded: false,
                    chip: .init(look: .on, trailing: .failed(failure: .timeout))
                ),
                BridgeSignalValueRow(
                    value: "0123456789012",
                    excluded: false,
                    chip: .init(look: .on, trailing: .searching)
                ),
            ]
        ),
        catalog: .numbers(
            rows: [
                BridgeSignalValueRow(
                    value: "LC 6006",
                    excluded: false,
                    chip: .init(look: .on, trailing: .searching)
                )
            ],
            candidates: Array(catalogCandidates.dropFirst())
        ),
        isrc: .read(
            isrcs: ["XX0000000001"],
            lookup: .failed(failure: .timeout),
            chip: .init(look: .on, trailing: .failed(failure: .timeout))
        ),
        search: .notNeeded,
        foundKinds: [],
        readingArtwork: false,
        artworkImage: nil
    )

    /// Every lookup answered empty.
    public static let identifyRunNothingFound = BridgeIdentifyRun(
        providers: [.musicBrainz, .discogs],
        discId: .read(discs: [
            BridgeDiscIdRow(
                discId: "Xx0Yy1Zz2Aa3Bb4Cc5Dd6Ee7-",
                lookup: .noMatch,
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
        catalog: .numbers(
            rows: [],
            candidates: Array(catalogCandidates.prefix(2))
        ),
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

    /// Settled, with the Disc ID and the barcode both matched.
    public static let identifyRunFound = BridgeIdentifyRun(
        providers: [.musicBrainz, .discogs],
        discId: .read(discs: [
            BridgeDiscIdRow(
                discId: "Xx0Yy1Zz2Aa3Bb4Cc5Dd6Ee7-",
                lookup: .found(count: 1),
                chip: .init(look: .found, trailing: .nothing)
            )
        ]),
        barcode: .rows(
            rows: [
                BridgeSignalValueRow(
                    value: "0123456789012",
                    excluded: false,
                    chip: .init(look: .found, trailing: .nothing)
                )
            ]
        ),
        catalog: .numbers(
            rows: [],
            candidates: Array(catalogCandidates.prefix(1))
        ),
        isrc: .absent,
        search: .notNeeded,
        foundKinds: [.discId, .barcode],
        readingArtwork: false,
        artworkImage: nil
    )

    /// The identifier band as its component board draws it: a Disc ID MusicBrainz
    /// matched twice, a barcode only Discogs matched once, no catalog number
    /// and no ISRC.
    public static let identifyRunBandBoard = BridgeIdentifyRun(
        providers: [.musicBrainz, .discogs],
        discId: .read(discs: [
            BridgeDiscIdRow(
                discId: "v8n2Kq1Z…",
                lookup: .found(count: 2),
                chip: .init(look: .found, trailing: .nothing)
            )
        ]),
        barcode: .rows(
            rows: [
                BridgeSignalValueRow(
                    value: "0 41234 56789 2",
                    excluded: false,
                    chip: .init(look: .found, trailing: .nothing)
                )
            ]
        ),
        catalog: .numbers(rows: [], candidates: []),
        isrc: .absent,
        search: .notNeeded,
        foundKinds: [.discId, .barcode],
        readingArtwork: false,
        artworkImage: nil
    )

    /// No Disc ID or barcode, only catalog numbers to pick from.
    static let identifyRunAwaitingCatalog = BridgeIdentifyRun(
        providers: [.musicBrainz, .discogs],
        discId: .absent,
        barcode: .absent,
        catalog: .numbers(
            rows: [],
            candidates: Array(catalogCandidates.prefix(2))
        ),
        isrc: .absent,
        search: .notNeeded,
        foundKinds: [],
        readingArtwork: false,
        artworkImage: nil
    )

    /// A cell nobody was asked because the person left its value out.
    static let leftOut = BridgeLookupState.notAsked(reason: .leftOut)
}

extension BridgeCatalogStep {
    /// The numbers step as core hands it over: the candidates with their
    /// count.
    static func numbers(
        rows: [BridgeSignalValueRow],
        candidates: [BridgeCatalogCandidate]
    ) -> BridgeCatalogStep {
        .numbers(
            rows: rows,
            candidates: candidates,
            candidateCount: UInt32(candidates.count)
        )
    }
}

extension BridgeIsrcStep {
    /// The codes as core hands them over: the first shown, the count of the
    /// rest. A fixture holds at least one code.
    static func read(
        isrcs: [String],
        lookup: BridgeLookupState,
        chip: BridgeChipState
    ) -> BridgeIsrcStep {
        guard let shown = isrcs.first else {
            preconditionFailure("an ISRC step that is read holds a code")
        }
        return .read(
            shown: shown,
            moreCount: UInt32(isrcs.count - 1),
            isrcs: isrcs,
            lookup: lookup,
            chip: chip
        )
    }
}
