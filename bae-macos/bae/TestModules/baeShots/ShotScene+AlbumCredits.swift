import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import AlbumPage
@testable import AlbumTracks
@testable import ComponentShots
@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import baeAppTestSupport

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
        uiStore.presentSheet { _ in
            MacReleaseDetailsContainer(
                releaseId: boardAlbumDetail().shownRelease.id,
                onDone: {}
            )
            .frame(width: 1_100, height: 820)
            .background(Theme.surfaceElevated)
            .background { DisableSheetAnimation() }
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
        .awaitingSheet()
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

    // MARK: - Fixtures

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
