import BaeKit
import BaeKitServices
import Foundation

/// The composers and works the library boards list and open: the
/// Composers view, Ada Lindqvist's page and her Low Tide Suite's page.
enum BoardComposers {
    /// The composers the Composers view lists, by name.
    static let composers: [BridgeComposerSummary] = [
        composer("Ada Lindqvist", works: 3),
        composer("Ines Varga", works: 1),
        composer("Mara Quill", works: 31),
        composer("Odile Fen", works: 3),
        composer("Pell Marsh", works: 1),
        composer("Tomas Brell", works: 2),
    ]

    /// Ada Lindqvist's page under her row: her works with the suite's parts
    /// set in, the releases that credit her, and the recordings that do.
    static let adaLindqvistRows: [BridgeComposerDetailRow] = [
        work("Low Tide Suite", cover: "Blue Room Sessions", heading: .works),
        work("I. Ebb", cover: "Blue Room Sessions", part: true),
        work("II. Slack Water", cover: "Blue Room Sessions", part: true),
        work("III. Flood", cover: "Blue Room Sessions", part: true),
        work("Harbor Waltz", cover: "Glass Harbor"),
        work("Nocturne for Two Pianos", cover: "Small Hours"),
        releaseCredit("Paper Lanterns", role: "Arranger", heading: .credits),
        releaseCredit("Late Arrivals", role: "Orchestrator"),
        trackCredit("Harbor Lights", on: "Low Tide Hours", heading: .recordings),
        trackCredit("Night Ferry", on: "Copper Sky"),
    ]
    .enumerated()
    .map { index, row in
        BridgeComposerDetailRow(id: Int64(index), heading: row.heading, item: row.item)
    }

    /// The Low Tide Suite's page: its three parts, the two releases that
    /// perform it and two of its recordings.
    static let lowTideSuite = suitePage(titled: "Low Tide Suite")

    /// The page of the suite the long-name boards draw: the Low Tide Suite's
    /// parts, releases and recordings under a title too long for the bar.
    static let longNamedSuite = suitePage(
        titled: "Low Tide Suite for String Quartet and Harbor Bells"
    )

    private static func suitePage(titled title: String) -> WorkPageValue {
        WorkPageValue(
            work: workSummary(title, cover: "Blue Room Sessions"),
            parts: ["I. Ebb", "II. Slack Water", "III. Flood"]
                .map {
                    workSummary($0, cover: "Blue Room Sessions")
                },
            releases: [
                BridgeWorkReleaseSummary(
                    releaseId: BoardLibrary.id("Blue Room Sessions release"),
                    albumId: BoardLibrary.id("Blue Room Sessions"),
                    albumTitle: "Blue Room Sessions",
                    name: .described(year: nil, media: [.worded(label: .verbatim(text: "CD"))]),
                    media: [],
                    cover: BoardArtwork.ref("Blue Room Sessions")
                ),
                BridgeWorkReleaseSummary(
                    releaseId: BoardLibrary.id("Glass Harbor release"),
                    albumId: BoardLibrary.id("Glass Harbor"),
                    albumTitle: "Glass Harbor",
                    name: .named(name: "LP · 2014 reissue"),
                    media: [],
                    cover: BoardArtwork.ref("Glass Harbor")
                ),
            ],
            tracks: [("I. Ebb", (7, 12)), ("II. Slack Water", (6, 48)), ("III. Flood", (8, 2))]
                .map { (part: String, length: (UInt32, UInt32)) in
                    BridgeListedTrack(
                        trackId: BoardLibrary.id("Low Tide Suite: \(part)"),
                        display: BridgeTrackDisplay(
                            title: "Low Tide Suite: \(part)",
                            artistLine: .named("Northlight String Quartet"),
                            albumId: BoardLibrary.id("Blue Room Sessions"),
                            releaseId: BoardLibrary.id("Blue Room Sessions release"),
                            albumTitle: "Blue Room Sessions",
                            coverImage: BoardArtwork.ref("Blue Room Sessions")
                        ),
                        durationClock: BoardLibrary.clock(length.0, length.1),
                        durationMs: (UInt64(length.0) * 60 + UInt64(length.1)) * 1_000,
                        rating: .hidden
                    )
                }
                .map { BridgeTrackRow(track: $0, current: nil) },
            sections: BridgeWorkSections(
                childWorkCount: 3,
                releaseCount: 2,
                trackCount: 3
            )
        )
    }

    private static func composer(_ name: String, works: Int) -> BridgeComposerSummary {
        BridgeComposerSummary(
            personId: BoardLibrary.id(name),
            name: name,
            countLine: BridgeCountLabel(key: "core.library.work_count", count: UInt64(works)),
            image: BoardArtwork.ref(name, type: .artist)
        )
    }

    private static func workSummary(_ title: String, cover: String) -> BridgeWorkSummary {
        BridgeWorkSummary(
            workId: BoardLibrary.id(title),
            title: title,
            composerNames: "Ada Lindqvist",
            representativeCover: BoardArtwork.ref(cover)
        )
    }

    /// A row of the composer page before core numbers it.
    private struct ComposerRow {
        let heading: BridgeComposerHeading?
        let item: BridgeComposerDetailItem
    }

    private static func work(
        _ title: String,
        cover: String,
        part: Bool = false,
        heading: BridgeComposerHeading? = nil
    ) -> ComposerRow {
        ComposerRow(
            heading: heading,
            item: .work(work: workSummary(title, cover: cover), part: part)
        )
    }

    private static func releaseCredit(
        _ album: String,
        role: String,
        heading: BridgeComposerHeading? = nil
    ) -> ComposerRow {
        ComposerRow(
            heading: heading,
            item: .releaseCredit(
                credit: BridgeReleaseRoleSummary(
                    releaseId: BoardLibrary.id("\(album) release"),
                    albumId: BoardLibrary.id(album),
                    albumTitle: album,
                    role: .word(role)
                )
            )
        )
    }

    private static func trackCredit(
        _ track: String,
        on album: String,
        heading: BridgeComposerHeading? = nil
    ) -> ComposerRow {
        ComposerRow(
            heading: heading,
            item: .trackCredit(
                credit: BridgeTrackRoleSummary(
                    track: BridgeListedTrack(
                        trackId: BoardLibrary.id("\(album) \(track)"),
                        display: BridgeTrackDisplay(
                            title: track,
                            artistLine: .named("Ada Lindqvist"),
                            albumId: BoardLibrary.id(album),
                            releaseId: BoardLibrary.id("\(album) release"),
                            albumTitle: album,
                            coverImage: BoardArtwork.ref(album)
                        ),
                        durationClock: BoardLibrary.clock(3, 0),
                        durationMs: 180_000,
                        rating: .hidden
                    ),
                    personId: BoardLibrary.id("Ada Lindqvist"),
                    personName: "Ada Lindqvist",
                    role: .word("Composer")
                )
            )
        )
    }
}
