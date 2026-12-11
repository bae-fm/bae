import BaeKit
import SwiftUI

@testable import AlbumPage
@testable import AlbumTracks
@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness

extension ShotScene {
    /// The board's Details with every kind of credit, or none, as
    /// `MacReleaseDetails`' preview draws them.
    static func releaseDetailsRow(credits: Bool = true) -> BridgeReleaseDetails
    {
        credits ? creditedBoardDetails() : boardDetails()
    }

    /// A release that states no label, country or catalog and has one
    /// musician and one production credit, as the preview's *Sections left
    /// out* row draws it.
    static func sparseReleaseDetails() -> BridgeReleaseDetails {
        var details = boardDetails()
        details.head.edition = nil
        details.head.catalogs = []
        details.creditSections = [
            .musicians(credits: [credit("Piano", ["Juno Vale"])]),
            .production(credits: [credit("Producer", ["Ines Varga"])]),
        ]
        return details
    }

    static func person(_ name: String) -> BridgeNameLink {
        BridgeNameLink(
            name: name,
            link: .artist(id: "artist-\(name)"),
            picture: BridgeImageRef(id: name, version: "1", imageType: .artist)
        )
    }

    static func credit(
        _ role: String,
        _ names: [String],
        _ tracks: BridgeCoveredTracks? = nil
    ) -> BridgeDetailsCredit {
        BridgeDetailsCredit(
            role: .word(role),
            people: names.map { person($0) },
            picture: names.first.map {
                BridgeImageRef(id: $0, version: "1", imageType: .artist)
            },
            tracks: tracks
        )
    }

    static func names(_ names: String...) -> BridgeFactLine {
        BridgeFactLine(
            separator: .localized(key: "core.label.list_separator"),
            terms: names.map { .worded(label: .verbatim(text: $0)) }
        )
    }

    /// A release's Details with its facts and catalogs, and no credits or
    /// works.
    static func boardDetails() -> BridgeReleaseDetails {
        let detail = boardAlbumDetail()
        let facts = BridgePressingFacts(
            area: .country(code: "US"),
            media: PreviewData.media(.cd),
            status: nil,
            packaging: nil,
            discogsDetails: []
        )
        let country = BridgeFactLine(
            separator: .localized(key: "core.audio.list_separator"),
            terms: bridgeEditionTerms(year: nil, labels: [], area: facts.area)
        )
        let medium = BridgeFactLine(
            separator: .localized(key: "core.audio.list_separator"),
            terms: bridgeMediaTerms(media: facts.media)
        )
        let audio = BridgeSourceAudioSummary.uniform(
            descriptor: BridgeSourceAudioDescriptor(
                layout: .file,
                format: PreviewData.previewReleaseAudioFormat
            )
        )
        let catalogs: [BridgeReleaseRecord] = [
            .musicBrainz, .discogs, .allMusic, .appleMusic, .bandcamp,
            .deezer, .genius, .musikSammler, .rateYourMusic, .spotify,
            .wikidata,
        ]
        .map { PreviewData.record($0, "\($0)-1") }
        return BridgeReleaseDetails(
            releaseId: detail.shownRelease.id,
            albumId: detail.album.id,
            title: detail.album.title,
            artistLine: detail.album.artistLine,
            cover: detail.shownRelease.cover,
            head: BridgeReleaseHead(
                year: 1992,
                editionYear: nil,
                edition: BridgeEditionLine(
                    label: names("Harbor Records"),
                    catalogNumber: names("HR-1042"),
                    country: country
                ),
                copy: BridgeCopyLine(
                    medium: medium,
                    length: .minutesOnly(minutes: 52)
                ),
                audio: audio,
                catalogs: catalogs
            ),
            // The Mac sheet draws the head, and no file or phone section.
            releaseSections: [],
            creditSections: []
        )
    }

    static func run(_ first: Int, _ last: Int? = nil)
        -> BridgeTrackRun
    {
        let last = last ?? first
        return BridgeTrackRun(
            first: String(first),
            last: String(last),
            count: UInt32(last - first + 1)
        )
    }

    static func covering(_ runs: BridgeTrackRun...)
        -> BridgeCoveredTracks
    {
        .runs(runs: runs)
    }

    static func one(_ position: Int) -> BridgeCoveredTracks {
        .one(position: String(position))
    }

    /// The board's Details with the credits and works its board draws.
    static func creditedBoardDetails() -> BridgeReleaseDetails {
        var details = boardDetails()
        details.creditSections = [
            .musicians(credits: boardMusicians()),
            .works(heading: .works, works: boardWorks()),
            .production(credits: boardProduction()),
            .other(credits: [
                credit("Liner notes", ["Ines Hart"]),
                credit("Photography", ["Mara Quill"]),
                credit("Design", ["Ada Morrow"]),
            ]),
        ]
        return details
    }

    static func boardMusicians() -> [BridgeDetailsCredit] {
        [
            credit("Piano", ["Juno Vale"]),
            credit(
                "Double bass",
                ["Tomas Reye"],
                covering(run(1), run(3, 4), run(7), run(9))
            ),
            credit("Drums", ["Oren Lusk"], covering(run(1), run(3), run(7))),
            credit(
                "Strings",
                ["Northlight String Quartet"],
                covering(run(4), run(9, 10))
            ),
        ]
    }

    static func boardWorks() -> [BridgeDetailsWork] {
        [
            work("work-suite", "Low Tide Suite", 0, ["Ada Lindqvist"]),
            work("work-ebb", "I. Ebb", 1, [], one(4)),
            work("work-slack", "II. Slack Water", 1, [], one(5)),
            work("work-flood", "III. Flood", 1, [], one(6)),
            work(
                "work-waltz",
                "Harbor Waltz",
                0,
                ["Ada Lindqvist"],
                one(9)
            ),
            work(
                "work-morning",
                "Slow Morning",
                0,
                ["Juno Vale", "Leo Brandt"],
                one(10)
            ),
        ]
    }

    static func boardProduction() -> [BridgeDetailsCredit] {
        [
            credit("Producer", ["Ines Varga"]),
            credit("Engineer", ["Pell Marsh"]),
            credit("Mixer", ["Pell Marsh"], covering(run(1, 6))),
            credit("Arranger", ["Ada Lindqvist"], covering(run(2), run(5))),
            credit("Mastering", ["Leo Brandt"]),
        ]
    }

    static func work(
        _ id: String,
        _ title: String,
        _ depth: UInt32,
        _ composers: [String],
        _ tracks: BridgeCoveredTracks? = nil
    ) -> BridgeDetailsWork {
        BridgeDetailsWork(
            workId: id,
            title: title,
            depth: depth,
            pageWorkId: id,
            composers: composers.isEmpty
                ? nil : BridgePeopleLine(people: composers.map { person($0) }),
            tracks: tracks
        )
    }
}
