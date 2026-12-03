import BaeKit
import Foundation

/// What the Details page and a track's Credits boards read: Low Tide Hours'
/// release, its credits and files, and its fourth track's credits.
enum BoardDetails {
    /// Low Tide Hours' Details with every kind of credit, or with none of
    /// them.
    static func releaseDetails(credits: Bool = true) -> BridgeReleaseDetails {
        let album = BoardAlbum.lowTideHours
        return BridgeReleaseDetails(
            releaseId: album.shownRelease.id,
            albumId: album.album.id,
            title: "Low Tide Hours",
            artistLine: .named("Mara Quill"),
            cover: nil,
            head: BridgeReleaseHead(
                year: nil,
                editionYear: nil,
                edition: nil,
                copy: nil,
                audio: nil,
                catalogs: []
            ),
            releaseSections: releaseSections,
            creditSections: credits ? creditSections : []
        )
    }

    /// The credits of Low Tide Hours' fourth track: the work it performs,
    /// then the musicians and production that cover it.
    static func trackCredits(works: Bool = true) -> BridgeTrackCredits {
        let performed = BridgeCreditsSection.works(
            heading: .work,
            works: [
                BridgeDetailsWork(
                    workId: BoardLibrary.id("Low Tide Suite: I. Ebb"),
                    title: "Low Tide Suite: I. Ebb",
                    depth: 0,
                    composers: BridgePeopleLine(people: [name("Ada Lindqvist")]),
                    tracks: nil
                )
            ]
        )
        return BridgeTrackCredits(
            trackId: BoardAlbum.playingTrackId,
            title: "Low Tide Hours",
            positionText: "4",
            sections: (works ? [performed] : []) + [
                .musicians(
                    credits: [
                        credit("Juno Vale", "Piano"),
                        credit("Tomas Reye", "Double bass"),
                        credit("Northlight String Quartet", "Strings"),
                    ]
                ),
                .production(
                    credits: [
                        credit("Ines Varga", "Producer"),
                        credit("Pell Marsh", "Engineer"),
                        credit("Pell Marsh", "Mixer"),
                        credit("Leo Brandt", "Mastering"),
                    ]
                ),
            ]
        )
    }

    private static var releaseSections: [BridgeReleaseSection] {
        [
            .release(
                facts: [
                    .label(line: line(["Harbor Records"])),
                    .catalogNumber(line: line(["HR-1042"])),
                    .country(line: line(["US"])),
                    .released(year: 1992),
                    .medium(line: line(["CD"])),
                    .length(duration: .minutesOnly(minutes: 52)),
                    .audio(
                        audio: .uniform(
                            descriptor: BridgeSourceAudioDescriptor(
                                layout: .file,
                                format: BridgeAudioFormat(
                                    codec: "FLAC",
                                    sampleRateHz: 44_100,
                                    bitsPerSample: 16,
                                    bitrateKbps: nil,
                                    channels: 2
                                )
                            )
                        )
                    ),
                ]
            ),
            .catalogs(
                records: [
                    BridgeReleaseRecord(
                        catalog: .musicBrainz,
                        url: url("https://example.com/musicbrainz/low-tide-hours")
                    ),
                    BridgeReleaseRecord(
                        catalog: .discogs,
                        url: url("https://example.com/discogs/low-tide-hours")
                    ),
                ]
            ),
            .files(
                files: [
                    file("Low Tide Hours.log", kind: .ripLog, size: 4_000),
                    file("Low Tide Hours.cue", kind: .cueSheet, size: 2_000),
                    file("booklet.pdf", kind: .pdf, size: 3_400_000),
                ]
            ),
        ]
    }

    private static var creditSections: [BridgeCreditsSection] {
        [
            .musicians(
                credits: [
                    credit("Juno Vale", "Piano"),
                    credit("Tomas Reye", "Double bass", runs: [(1, 1), (3, 4), (7, 7), (9, 9)]),
                    credit("Oren Lusk", "Drums", runs: [(1, 1), (3, 3), (7, 7)]),
                    credit("Northlight String Quartet", "Strings", runs: [(4, 4), (9, 10)]),
                ]
            ),
            .works(
                heading: .works,
                works: [
                    work("Low Tide Suite", composers: ["Ada Lindqvist"]),
                    work("I. Ebb", depth: 1, runs: [(4, 4)]),
                    work("II. Slack Water", depth: 1, runs: [(5, 5)]),
                    work("III. Flood", depth: 1, runs: [(6, 6)]),
                    work("Harbor Waltz", composers: ["Ada Lindqvist"], runs: [(9, 9)]),
                    work("Slow Morning", composers: ["Juno Vale", "Leo Brandt"], runs: [(10, 10)]),
                ]
            ),
            .production(
                credits: [
                    credit("Ines Varga", "Producer"),
                    credit("Pell Marsh", "Engineer"),
                    credit("Pell Marsh", "Mixer", runs: [(1, 6)]),
                    credit("Ada Lindqvist", "Arranger", runs: [(2, 2), (5, 5)]),
                    credit("Leo Brandt", "Mastering"),
                ]
            ),
            .other(
                credits: [
                    credit("Ines Hart", "Liner notes"),
                    credit("Mara Quill", "Photography"),
                    credit("Ada Morrow", "Design"),
                ]
            ),
        ]
    }

    /// The terms of one line of a fact, worded as they are printed.
    private static func line(_ terms: [String]) -> BridgeFactLine {
        BridgeFactLine(
            separator: .verbatim(text: ", "),
            terms: terms.map { .worded(label: .verbatim(text: $0)) }
        )
    }

    /// A name with no page, as the boards draw it plain.
    private static func name(_ text: String) -> BridgeNameLink {
        BridgeNameLink(name: text, link: nil, picture: nil)
    }

    /// A credit of `role` for `person`, covering the tracks of `runs`, each
    /// the first and last track of a run of consecutive tracks; every track
    /// when there are none.
    static func credit(
        _ person: String,
        _ role: String,
        runs: [(Int, Int)] = []
    ) -> BridgeDetailsCredit {
        BridgeDetailsCredit(
            role: .word(role),
            people: [name(person)],
            picture: nil,
            tracks: covered(runs)
        )
    }

    private static func work(
        _ title: String,
        depth: UInt32 = 0,
        composers: [String] = [],
        runs: [(Int, Int)] = []
    ) -> BridgeDetailsWork {
        BridgeDetailsWork(
            workId: BoardLibrary.id(title),
            title: title,
            depth: depth,
            composers: composers.isEmpty
                ? nil : BridgePeopleLine(people: composers.map(name)),
            tracks: covered(runs)
        )
    }

    /// The tracks of `runs`; nil for none, which covers every track.
    private static func covered(_ runs: [(Int, Int)]) -> BridgeCoveredTracks? {
        guard let only = runs.first else { return nil }
        if runs.count == 1, only.0 == only.1 { return .one(position: String(only.0)) }
        return .runs(runs: runs.map(run))
    }

    private static func run(_ first: Int, _ last: Int) -> BridgeTrackRun {
        BridgeTrackRun(first: String(first), last: String(last), count: UInt32(last - first + 1))
    }

    private static func file(_ name: String, kind: BridgeFileKind, size: UInt64) -> BridgeFile {
        BridgeFile(
            id: BoardLibrary.id(name),
            originalFilename: name,
            name: name,
            folder: nil,
            kind: kind,
            fileSize: size,
            contentType: "application/octet-stream",
            isImage: false,
            audioFormat: nil
        )
    }

    private static func url(_ text: String) -> URL {
        guard let url = URL(string: text) else { preconditionFailure("not a URL: \(text)") }
        return url
    }
}
