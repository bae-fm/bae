import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// The album's Details sheet over the album page (`mac.album.credits`),
    /// the same sheet for a release with no credits (`mac.album.credits.none`),
    /// and a track's Credits popover (`mac.album.track-credits`).
    static let albumCreditsScenes: [ShotScene] = [
        ShotScene(
            id: "mac.album.credits",
            size: albumCreditsSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumDetailsStage(details: creditedBoardDetails())
        },
        ShotScene(
            id: "mac.album.credits.none",
            size: albumCreditsSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumDetailsStage(details: boardDetails())
        },
        ShotScene(
            id: "mac.album.track-credits",
            size: albumCreditsSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            trackCreditsStage()
        },
    ]

    private static let albumCreditsSize = CGSize(width: 1_200, height: 1_100)

    /// The page with Details open over it, once the sheet's read answers.
    private static func albumDetailsStage(
        details: BridgeReleaseDetails
    ) -> ShotStage {
        let uiStore = UiStore()
        let detailAnswered = AlbumDetailAnswered()
        let answered = AlbumDetailAnswered()
        var backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            openAlbum: true,
            detailAnswered: detailAnswered
        )
        backing.albumDetailsReads = AlbumDetailsReads(releaseDetails: {
            .fixed(answers: UnansweredCount()) { _ in
                Task { @MainActor in answered.answered = true }
                return details
            }
        })
        uiStore.presentModal {
            MacReleaseDetails(
                releaseId: details.releaseId,
                onDone: {}
            )
            .frame(width: 1_100, height: 820)
            .background(Theme.surfaceElevated)
        }
        let images = coverGalleryImages()
        return ShotStage(
            ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: boardPlayback(),
                images: images,
                size: albumCreditsSize
            ),
            images: images
        ) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
                && detailAnswered.answered && answered.answered
        }
    }

    /// The page with the Credits popover of the fourth track open over it.
    private static func trackCreditsStage() -> ShotStage {
        let uiStore = UiStore()
        let detailAnswered = AlbumDetailAnswered()
        let answered = AlbumDetailAnswered()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            openAlbum: true,
            detailAnswered: detailAnswered
        )
        let credits = boardTrackCredits()
        let reads = AlbumDetailsReads(trackCredits: {
            .fixed(answers: UnansweredCount()) { _ in
                Task { @MainActor in answered.answered = true }
                return credits
            }
        })
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(),
            images: images,
            size: albumCreditsSize
        )
        return ShotStage(
            OverWindow.popover(
                MacTrackCredits(
                    reads: reads,
                    trackId: credits.trackId,
                    onOpen: { _ in },
                    onOpenWork: { _ in },
                    onClose: {}
                ),
                bottom: 160,
                trailing: 460,
                arrowFromTrailing: 190,
                over: window
            ),
            images: images
        ) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
                && detailAnswered.answered && answered.answered
        }
    }

    // MARK: - Details for the component's shots

    /// The board's Details with every kind of credit, or none, as
    /// `MacReleaseDetails`' preview draws them, with no page for the name
    /// `withoutPage`.
    static func releaseDetailsRow(
        credits: Bool = true,
        withoutPage: String? = nil
    ) -> BridgeReleaseDetails {
        var details = credits ? creditedBoardDetails() : boardDetails()
        guard let withoutPage else { return details }
        func unlinked(_ people: [BridgeNameLink]) -> [BridgeNameLink] {
            people.map {
                $0.name == withoutPage
                    ? BridgeNameLink(name: $0.name, link: nil) : $0
            }
        }
        func unlinked(_ credits: [BridgeDetailsCredit])
            -> [BridgeDetailsCredit]
        {
            credits.map {
                BridgeDetailsCredit(
                    role: $0.role,
                    people: unlinked($0.people),
                    tracks: $0.tracks
                )
            }
        }
        details.creditSections = details.creditSections.map { section in
            switch section {
            case .musicians(let credits):
                .musicians(credits: unlinked(credits))
            case .production(let credits):
                .production(credits: unlinked(credits))
            case .other(let credits):
                .other(credits: unlinked(credits))
            case .works(let heading, let works):
                .works(heading: heading, works: works)
            }
        }
        return details
    }

    /// A release that states no label, country or catalog and has one
    /// musician and one production credit, as the preview's *Sections left
    /// out* row draws it.
    static func sparseReleaseDetails() -> BridgeReleaseDetails {
        var details = boardDetails()
        details.releaseSections = [
            .release(
                facts: details.releaseSections.flatMap { section in
                    guard case .release(let facts) = section else { return [] }
                    return facts.filter {
                        switch $0 {
                        case .label, .catalogNumber, .country: false
                        default: true
                        }
                    }
                }
            )
        ]
        details.creditSections = [
            .musicians(credits: [credit("Piano", ["Juno Vale"])]),
            .production(credits: [credit("Producer", ["Ines Varga"])]),
        ]
        return details
    }

    // MARK: - Fixtures

    private static func run(_ first: Int, _ last: Int? = nil)
        -> BridgeTrackRun
    {
        let last = last ?? first
        return BridgeTrackRun(
            first: String(first),
            last: String(last),
            count: UInt32(last - first + 1)
        )
    }

    private static func covering(_ runs: BridgeTrackRun...)
        -> BridgeCoveredTracks
    {
        .runs(runs: runs)
    }

    private static func one(_ position: Int) -> BridgeCoveredTracks {
        .one(position: String(position))
    }

    private static func person(_ name: String) -> BridgeNameLink {
        BridgeNameLink(name: name, link: .artist(id: "artist-\(name)"))
    }

    private static func credit(
        _ role: String,
        _ names: [String],
        _ tracks: BridgeCoveredTracks? = nil
    ) -> BridgeDetailsCredit {
        BridgeDetailsCredit(
            role: .word(role),
            people: names.map { person($0) },
            tracks: tracks
        )
    }

    private static func names(_ names: String...) -> BridgeFactLine {
        BridgeFactLine(
            separator: .localized(key: "core.label.list_separator"),
            terms: names.map { .worded(label: .verbatim(text: $0)) }
        )
    }

    /// A release's Details with its facts and catalogs, and no credits or
    /// works.
    private static func boardDetails() -> BridgeReleaseDetails {
        let detail = boardAlbumDetail()
        let facts = BridgePressingFacts(
            area: .country(code: "US"),
            media: PreviewData.media(.cd),
            status: nil,
            packaging: nil,
            discogsDetails: []
        )
        return BridgeReleaseDetails(
            releaseId: detail.shownRelease.id,
            albumId: detail.album.id,
            title: detail.album.title,
            artistLine: detail.album.artistLine,
            cover: detail.shownRelease.summary.cover,
            releaseSections: [
                .release(facts: [
                    .label(line: names("Harbor Records")),
                    .catalogNumber(line: names("HR-1042")),
                    .country(
                        line: BridgeFactLine(
                            separator: .localized(
                                key: "core.audio.list_separator"
                            ),
                            terms: bridgeEditionTerms(
                                year: nil,
                                labels: [],
                                area: facts.area
                            )
                        )
                    ),
                    .released(year: 1992),
                    .medium(
                        line: BridgeFactLine(
                            separator: .localized(
                                key: "core.audio.list_separator"
                            ),
                            terms: bridgeMediaTerms(media: facts.media)
                        )
                    ),
                    .length(duration: .minutesOnly(minutes: 52)),
                    .audio(
                        audio: .uniform(
                            descriptor: BridgeSourceAudioDescriptor(
                                layout: .file,
                                format: PreviewData.previewReleaseAudioFormat
                            )
                        )
                    ),
                ]),
                .catalogs(
                    records: [
                        .musicBrainz, .discogs, .allMusic, .appleMusic,
                        .bandcamp, .deezer, .genius, .musikSammler,
                        .rateYourMusic, .spotify, .wikidata,
                    ]
                    .map { PreviewData.record($0, "\($0)-1") }
                ),
            ],
            creditSections: []
        )
    }

    /// The board's Details with the credits and works its board draws.
    private static func creditedBoardDetails() -> BridgeReleaseDetails {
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

    private static func boardMusicians() -> [BridgeDetailsCredit] {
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

    private static func boardWorks() -> [BridgeDetailsWork] {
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

    private static func boardProduction() -> [BridgeDetailsCredit] {
        [
            credit("Producer", ["Ines Varga"]),
            credit("Engineer", ["Pell Marsh"]),
            credit("Mixer", ["Pell Marsh"], covering(run(1, 6))),
            credit("Arranger", ["Ada Lindqvist"], covering(run(2), run(5))),
            credit("Mastering", ["Leo Brandt"]),
        ]
    }

    private static func work(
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
            composers: composers.isEmpty
                ? nil : BridgePeopleLine(people: composers.map { person($0) }),
            tracks: tracks
        )
    }

    /// The Credits of the board's fourth track.
    private static func boardTrackCredits() -> BridgeTrackCredits {
        BridgeTrackCredits(
            trackId: "track-4",
            title: "Low Tide Hours",
            positionText: "4",
            sections: [
                .works(
                    heading: .work,
                    works: [
                        work(
                            "work-ebb",
                            "Low Tide Suite: I. Ebb",
                            0,
                            ["Ada Lindqvist"]
                        )
                    ]
                ),
                .musicians(credits: [
                    credit("Piano", ["Juno Vale"]),
                    credit("Double bass", ["Tomas Reye"]),
                    credit("Strings", ["Northlight String Quartet"]),
                ]),
                .production(credits: [
                    credit("Producer", ["Ines Varga"]),
                    credit("Engineer", ["Pell Marsh"]),
                    credit("Mixer", ["Pell Marsh"]),
                    credit("Mastering", ["Leo Brandt"]),
                ]),
            ]
        )
    }
}
