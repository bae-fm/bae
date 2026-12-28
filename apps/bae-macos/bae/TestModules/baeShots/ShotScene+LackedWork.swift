import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

/// The page of a work the library lacks, as the boards draw it: opened from
/// its artist's page, with its work read, on its first load, and while the
/// device is offline.
extension ShotScene {
    static let lackedWorkScenes: [ShotScene] = [
        ShotScene(
            id: "mac.library.person.lacked-work",
            size: CGSize(width: 1200, height: 860),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            lackedWorkStage(boardLackedWork(keptWork), height: 860)
        },
        ShotScene(
            id: "mac.library.person.lacked-work-fetching",
            size: CGSize(width: 1200, height: 640),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            lackedWorkStage(boardLackedWork(.fetching), height: 640)
        },
        ShotScene(
            id: "mac.library.person.lacked-work-unreachable",
            size: CGSize(width: 1200, height: 640),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            lackedWorkStage(
                boardLackedWork(.unread(failure: .unreachable)),
                height: 640
            )
        },
    ]

    /// The window with `work`'s page over Odile Fen's in the Artists view.
    private static func lackedWorkStage(
        _ work: BridgeLackedWork,
        height: CGFloat
    ) -> ShotStage {
        let person = BoardPerson.odile
        let uiStore = UiStore()
        let answered = AlbumDetailAnswered()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            artists: person.list.map {
                artistSummary($0, albums: 1)
            },
            personReads: personPage(person),
            workPageReads: WorkPageReads(lackedWork: {
                .fixed(answers: UnansweredCount()) { _ in
                    Task { @MainActor in answered.answered = true }
                    return work
                }
            })
        )
        uiStore.setLibraryBrowserMode(.artists)
        backing.session.selectArtist(person.name)
        uiStore.openLackedWork(work.title)
        let images = coverGalleryImages()
        return ShotStage(
            ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: playingGlassWeather(),
                images: images,
                size: CGSize(width: 1200, height: height)
            ),
            images: images
        ) {
            answered.answered
        }
    }

    private static func boardLackedWork(_ content: BridgeLackedWorkContent)
        -> BridgeLackedWork
    {
        BridgeLackedWork(
            title: "Second Harbor",
            musicbrainzUrl: URL(string: "https://example.com/musicbrainz")!,
            heldWorkId: nil,
            content: content
        )
    }

    /// The work the board's page shows once bae keeps it.
    private static let keptWork = BridgeLackedWorkContent.kept(
        work: BridgeKeptLackedWork(
            workType: "Suite",
            writers: [
                writer(
                    "Odile Fen",
                    "Composer",
                    picture: BridgeImageRef(
                        id: "Odile Fen",
                        version: "1",
                        imageType: .artist
                    )
                ),
                writer("Tomas Brell", "Lyricist", picture: nil),
            ],
            parts: [part("I. Outbound"), part("II. Breakwater")]
        )
    )

    private static func writer(
        _ name: String,
        _ role: String,
        picture: BridgeImageRef?
    ) -> BridgeLackedWorkWriter {
        BridgeLackedWorkWriter(
            name: name,
            link: .artist(id: name),
            picture: picture,
            role: .word(role)
        )
    }

    private static func part(_ title: String) -> BridgeLackedWorkPart {
        BridgeLackedWorkPart(
            page: .lacked(workKey: title),
            title: title,
            writers: "Odile Fen"
        )
    }
}
