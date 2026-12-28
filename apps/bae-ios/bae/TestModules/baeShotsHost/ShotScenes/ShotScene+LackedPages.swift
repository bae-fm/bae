@testable import BaeKitServices
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

/// The pages of an album and of a work the library lacks (`ios.library.person.lacked-album`,
/// `.lacked-work`), as the boards draw them: opened from a person's page, with what the
/// catalog says read, on its first load, and while the device is offline.
extension ShotScene {
    static let lackedPageScenes: [ShotScene] = [
        ShotScene(id: "ios.library.person.lacked-album") {
            lackedAlbumPage(lanternYear(keptAlbum))
        },
        ShotScene(id: "ios.library.person.lacked-album-fetching") {
            lackedAlbumPage(lanternYear(.fetching(credit: "Odile Fen")))
        },
        ShotScene(id: "ios.library.person.lacked-album-unreachable") {
            lackedAlbumPage(
                lanternYear(
                    .unread(
                        credit: "Odile Fen",
                        catalog: "MusicBrainz",
                        failure: .unreachable
                    )
                )
            )
        },
        ShotScene(id: "ios.library.person.lacked-work") {
            lackedWorkPage(secondHarbor(keptWork))
        },
        ShotScene(id: "ios.library.person.lacked-work-fetching") {
            lackedWorkPage(secondHarbor(.fetching))
        },
        ShotScene(id: "ios.library.person.lacked-work-unreachable") {
            lackedWorkPage(secondHarbor(.unread(failure: .unreachable)))
        },
    ]

    /// `page` over the library, with the boards' track in the bar.
    private static func lackedAlbumPage(_ page: BridgeLackedAlbum) -> ShotStage {
        let shot = ShotLibrary(elapsed: 72, track: .glassWeather)
        let album = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) { (_: String) in page }
        )
        shot.albumDetailsReads = AlbumDetailsReads(lackedAlbum: { album })
        shot.playing()
        return shot.stage(IosLibraryLackedAlbum(itemId: "lantern-year", back: Text("Back")))
    }

    /// `page` over the library, with the boards' track in the bar.
    private static func lackedWorkPage(_ page: BridgeLackedWork) -> ShotStage {
        let shot = ShotLibrary(elapsed: 72, track: .glassWeather)
        let work = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) { (_: String) in page }
        )
        shot.library = Library(workPageReads: WorkPageReads(lackedWork: { work }))
        shot.playing()
        return shot.stage(IosLibraryLackedWork(workKey: "second-harbor", back: Text("Back")))
    }

    private static func lanternYear(_ content: BridgeLackedAlbumContent) -> BridgeLackedAlbum {
        // bae reads the release's records with it, and until then has the
        // listing's alone.
        var catalogs = [
            BridgeReleaseRecord(catalog: .musicBrainz, url: catalogURL("musicbrainz"))
        ]
        if case .kept = content {
            catalogs.append(
                BridgeReleaseRecord(catalog: .discogs, url: catalogURL("discogs/284731"))
            )
        }
        return BridgeLackedAlbum(
            title: "Lantern Year",
            year: 1968,
            coverUrl: "Lantern Year",
            catalogs: catalogs,
            heldAlbumId: nil,
            content: content
        )
    }

    private static func secondHarbor(_ content: BridgeLackedWorkContent) -> BridgeLackedWork {
        BridgeLackedWork(
            title: "Second Harbor",
            musicbrainzUrl: catalogURL("musicbrainz"),
            heldWorkId: nil,
            content: content
        )
    }

    private static func catalogURL(_ path: String) -> URL {
        guard let url = URL(string: "https://example.com/\(path)") else {
            preconditionFailure("not a URL: \(path)")
        }
        return url
    }

    /// The release the board's page shows once bae keeps it.
    private static var keptAlbum: BridgeLackedAlbumContent {
        .kept(
            album: BridgeKeptLackedAlbum(
                artistLine: .named("Odile Fen"),
                discogsPage: nil,
                trackGroups: [
                    BridgeLackedTrackGroup(
                        heading: nil,
                        tracks: [
                            lackedTrack(1, "Paper Weather", 3, 58),
                            lackedTrack(2, "Second Harbor", 4, 41),
                            lackedTrack(3, "Lantern Year", 5, 12),
                            lackedTrack(4, "Salt Road", 3, 27),
                            lackedTrack(5, "Low Fires", 4, 5),
                            lackedTrack(6, "The Borrowed Van", 2, 52),
                            lackedTrack(7, "Ferry Lights", 4, 33),
                            lackedTrack(8, "Winter Radio", 3, 49),
                            lackedTrack(9, "Slow Orchard", 6, 10),
                        ],
                        secondColumnStart: 5
                    )
                ],
                sections: [
                    .musicians(credits: [
                        BoardDetails.credit("Odile Fen", "Vocals and pedal steel"),
                        BoardDetails.credit("Juno Vale", "Piano", runs: [(2, 2), (7, 7)]),
                        BoardDetails.credit("Tomas Reye", "Double bass"),
                    ]),
                    .works(
                        heading: .works,
                        works: [
                            BoardDetails.work(
                                "Paper Weather",
                                composers: ["Odile Fen"],
                                runs: [(1, 1)]
                            ),
                            BoardDetails.work(
                                "Second Harbor",
                                composers: ["Odile Fen"],
                                runs: [(2, 2)]
                            ),
                        ]
                    ),
                    .production(credits: [
                        BoardDetails.credit("Ines Varga", "Producer"),
                        BoardDetails.credit("Pell Marsh", "Engineer"),
                    ]),
                ]
            )
        )
    }

    /// The work the board's page shows once bae keeps it.
    private static var keptWork: BridgeLackedWorkContent {
        .kept(
            work: BridgeKeptLackedWork(
                workType: "Suite",
                writers: [
                    writer(
                        "Odile Fen",
                        "Composer",
                        picture: BoardArtwork.ref("Odile Fen", type: .artist)
                    ),
                    writer("Tomas Brell", "Lyricist", picture: nil),
                ],
                parts: [lackedPart("I. Outbound"), lackedPart("II. Breakwater")]
            )
        )
    }

    private static func lackedTrack(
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

    private static func lackedPart(_ title: String) -> BridgeLackedWorkPart {
        BridgeLackedWorkPart(page: .lacked(workKey: title), title: title, writers: "Odile Fen")
    }
}
