import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import AlbumPage
@testable import ComponentShots
@testable import Fixtures
@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

/// The page of an album the library lacks, as the boards draw it: opened from
/// its artist's page, with its release read, on its first load, and while the
/// device is offline.
extension ShotScene {
    static let lackedAlbumScenes: [ShotScene] = [
        ShotScene(
            id: "mac.library.person.lacked-album",
            size: CGSize(width: 1200, height: 1060),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            lackedAlbumStage(boardLackedAlbum(kept), height: 1060)
        },
        ShotScene(
            id: "mac.library.person.lacked-album-fetching",
            size: CGSize(width: 1200, height: 640),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            lackedAlbumStage(
                boardLackedAlbum(.fetching(credit: "Odile Fen")),
                height: 640
            )
        },
        ShotScene(
            id: "mac.library.person.lacked-album-unreachable",
            size: CGSize(width: 1200, height: 640),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            lackedAlbumStage(
                boardLackedAlbum(
                    .unread(
                        credit: "Odile Fen",
                        catalog: "MusicBrainz",
                        failure: .unreachable
                    )
                ),
                height: 640
            )
        },
    ]

    /// The window with `album`'s page over Odile Fen's in the Artists view.
    private static func lackedAlbumStage(
        _ album: BridgeLackedAlbum,
        height: CGFloat
    ) -> ShotStage {
        let person = BoardPerson.odile
        let uiStore = UiStore()
        let answered = AlbumDetailAnswered()
        var backing = boardLibraryBacking(
            uiStore: uiStore,
            artists: person.list.map {
                artistSummary($0, albums: 1)
            },
            personReads: personPage(person)
        )
        backing.albumDetailsReads = AlbumDetailsReads(lackedAlbum: {
            .fixed(answers: UnansweredCount()) { _ in
                Task { @MainActor in answered.answered = true }
                return album
            }
        })
        uiStore.setLibraryBrowserMode(.artists)
        backing.session.selectArtist(person.name)
        uiStore.openLackedAlbum(album.title)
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

    private static func boardLackedAlbum(_ content: BridgeLackedAlbumContent)
        -> BridgeLackedAlbum
    {
        BridgeLackedAlbum(
            title: "Lantern Year",
            year: 1968,
            coverUrl: "Lantern Year",
            catalogs: catalogs(content),
            heldAlbumId: nil,
            content: content
        )
    }

    /// bae reads the release's records with it, and until then has the
    /// listing's alone.
    private static func catalogs(_ content: BridgeLackedAlbumContent)
        -> [BridgeReleaseRecord]
    {
        let musicBrainz = BridgeReleaseRecord(
            catalog: .musicBrainz,
            url: URL(string: "https://example.com/musicbrainz")!
        )
        switch content {
        case .kept:
            return [
                musicBrainz,
                BridgeReleaseRecord(
                    catalog: .discogs,
                    url: URL(string: "https://example.com/discogs/284731")!
                ),
            ]
        case .fetching, .unread:
            return [musicBrainz]
        }
    }

    /// The release the board's page shows once bae keeps it.
    private static let kept = BridgeLackedAlbumContent.kept(
        album: BridgeKeptLackedAlbum(
            artistLine: creditLine("Odile Fen"),
            discogsPage: nil,
            trackGroups: [
                BridgeLackedTrackGroup(
                    heading: nil,
                    tracks: [
                        track(1, "Paper Weather", 3, 58),
                        track(2, "Second Harbor", 4, 41),
                        track(3, "Lantern Year", 5, 12),
                        track(4, "Salt Road", 3, 27),
                        track(5, "Low Fires", 4, 5),
                        track(6, "The Borrowed Van", 2, 52),
                        track(7, "Ferry Lights", 4, 33),
                        track(8, "Winter Radio", 3, 49),
                        track(9, "Slow Orchard", 6, 10),
                    ],
                    secondColumnStart: 5
                )
            ],
            sections: [
                .musicians(credits: [
                    credit("Vocals and pedal steel", ["Odile Fen"]),
                    credit("Piano", ["Juno Vale"], covering(run(2), run(7))),
                    credit("Double bass", ["Tomas Reye"]),
                ]),
                .works(
                    heading: .works,
                    works: [
                        work(
                            "work-paper",
                            "Paper Weather",
                            0,
                            ["Odile Fen"],
                            .one(position: "1")
                        ),
                        work(
                            "work-harbor",
                            "Second Harbor",
                            0,
                            ["Odile Fen"],
                            .one(position: "2")
                        ),
                    ]
                ),
                .production(credits: [
                    credit("Producer", ["Ines Varga"]),
                    credit("Engineer", ["Pell Marsh"]),
                ]),
            ]
        )
    )

    private static func creditLine(_ name: String) -> BridgeCreditLine {
        BridgeCreditLine(names: [
            BridgeCreditedName(
                name: name,
                join: nil,
                link: .artist(id: name)
            )
        ])
    }

    private static func track(
        _ position: Int,
        _ title: String,
        _ minutes: UInt32,
        _ seconds: UInt32
    ) -> BridgeLackedTrack {
        BridgeLackedTrack(
            position: String(position),
            title: title,
            artistLine: nil,
            duration: BridgeDurationClock(
                negative: false,
                hours: nil,
                minutes: minutes,
                seconds: seconds
            )
        )
    }
}
