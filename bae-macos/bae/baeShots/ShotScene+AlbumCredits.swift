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
        let album = boardAlbumDetail().album
        uiStore.presentModal {
            MacReleaseDetails(
                releaseId: details.id,
                albumTitle: album.title,
                artist: album.artistLine.text,
                albumYear: album.year,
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
                    positionText: "4",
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

    private static func person(
        _ name: String,
        linked: Bool = true
    ) -> BridgeNameLink {
        BridgeNameLink(
            name: name,
            link: linked ? .artist(id: "artist-\(name)") : nil
        )
    }

    private static func credit(
        _ role: String,
        _ names: [String],
        _ tracks: [BridgeTrackRun] = []
    ) -> BridgeDetailsCredit {
        BridgeDetailsCredit(
            role: .word(role),
            people: names.map { person($0) },
            tracks: tracks
        )
    }

    private static func boardFile(
        _ name: String,
        _ kind: BridgeFileKind,
        size: UInt64
    ) -> BridgeFile {
        BridgeFile(
            id: "file-\(name)",
            originalFilename: name,
            name: name,
            folder: nil,
            kind: kind,
            fileSize: size,
            contentType: "text/plain",
            isImage: false,
            audioFormat: nil
        )
    }

    /// A release's Details with its facts, catalogs and files, and no
    /// credits or works.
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
            id: detail.shownRelease.id,
            albumId: detail.album.id,
            distinctYear: nil,
            labels: [
                BridgeLabelLine(
                    names: ["Harbor Records"],
                    catalogNumbers: ["HR-1042"]
                )
            ],
            facts: facts,
            areaTerms: bridgeAreaTerms(facts: facts),
            mediaTerms: bridgeMediaTerms(media: facts.media),
            pressingDetails: [],
            totalDuration: .minutesOnly(minutes: 52),
            sourceAudio: .uniform(
                descriptor: BridgeSourceAudioDescriptor(
                    layout: .file,
                    format: PreviewData.previewReleaseAudioFormat
                )
            ),
            records: [
                PreviewData.record(.discogs, "discogs-1"),
                PreviewData.record(.musicBrainz, "musicbrainz-1"),
            ],
            otherFiles: [
                boardFile("Low Tide Hours.log", .ripLog, size: 4_096),
                boardFile("Low Tide Hours.cue", .cueSheet, size: 2_048),
                boardFile("booklet.pdf", .pdf, size: 3_400_000),
            ],
            musicians: [],
            works: [],
            production: [],
            other: []
        )
    }

    /// The board's Details with the credits and works its board draws.
    private static func creditedBoardDetails() -> BridgeReleaseDetails {
        var details = boardDetails()
        details.musicians = [
            credit("Piano", ["Juno Vale"]),
            credit(
                "Double bass",
                ["Tomas Reye"],
                [run(1), run(3, 4), run(7), run(9)]
            ),
            credit("Drums", ["Oren Lusk"], [run(1), run(3), run(7)]),
            credit(
                "Strings",
                ["Northlight String Quartet"],
                [run(4), run(9, 10)]
            ),
        ]
        details.works = [
            BridgeDetailsWork(
                workId: "work-suite",
                title: "Low Tide Suite",
                depth: 0,
                composers: [person("Ada Lindqvist")],
                tracks: []
            ),
            suitePart("work-ebb", "I. Ebb", run(4)),
            suitePart("work-slack", "II. Slack Water", run(5)),
            suitePart("work-flood", "III. Flood", run(6)),
            BridgeDetailsWork(
                workId: "work-waltz",
                title: "Harbor Waltz",
                depth: 0,
                composers: [person("Ada Lindqvist")],
                tracks: [run(9)]
            ),
            BridgeDetailsWork(
                workId: "work-morning",
                title: "Slow Morning",
                depth: 0,
                composers: [person("Juno Vale"), person("Leo Brandt")],
                tracks: [run(10)]
            ),
        ]
        details.production = [
            credit("Producer", ["Ines Varga"]),
            credit("Engineer", ["Pell Marsh"]),
            credit("Mixer", ["Pell Marsh"], [run(1, 6)]),
            credit("Arranger", ["Ada Lindqvist"], [run(2), run(5)]),
            credit("Mastering", ["Leo Brandt"]),
        ]
        details.other = [
            credit("Liner notes", ["Ines Hart"]),
            credit("Photography", ["Mara Quill"]),
            credit("Design", ["Ada Morrow"]),
        ]
        return details
    }

    private static func suitePart(
        _ id: String,
        _ title: String,
        _ track: BridgeTrackRun
    ) -> BridgeDetailsWork {
        BridgeDetailsWork(
            workId: id,
            title: title,
            depth: 1,
            composers: [],
            tracks: [track]
        )
    }

    /// The Credits of the board's fourth track.
    private static func boardTrackCredits() -> BridgeTrackCredits {
        BridgeTrackCredits(
            trackId: "track-4",
            title: "Low Tide Hours",
            works: [
                BridgeTrackCreditsWork(
                    workId: "work-ebb",
                    title: "Low Tide Suite: I. Ebb",
                    composers: [person("Ada Lindqvist")]
                )
            ],
            musicians: [
                credit("Piano", ["Juno Vale"]),
                credit("Double bass", ["Tomas Reye"]),
                credit("Strings", ["Northlight String Quartet"]),
            ],
            production: [
                credit("Producer", ["Ines Varga"]),
                credit("Engineer", ["Pell Marsh"]),
                credit("Mixer", ["Pell Marsh"]),
                credit("Mastering", ["Leo Brandt"]),
            ]
        )
    }
}
