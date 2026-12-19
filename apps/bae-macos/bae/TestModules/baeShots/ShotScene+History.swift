import BaeKit
import BaeKitServices
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The side pane's History tab: Ana's and Ben's plays of today and
    /// yesterday, no plays at all, and no plays from Ben, as the boards draw
    /// it.
    static let historyScenes: [ShotScene] = [
        ShotScene(
            id: "mac.playback.side-history",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            historyWindow(plays: boardPlays)
        },
        ShotScene(
            id: "mac.playback.side-history.empty",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            historyWindow(plays: [])
        },
        ShotScene(
            id: "mac.playback.side-history.none-from-person",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            historyWindow(plays: [], person: benMemberId)
        },
        ShotScene(
            id: "mac.playback.side-history.track-menu",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            historyWindow(plays: boardPlays, menuAt: CGPoint(x: 920, y: 230))
        },
    ]

    /// The window with the side pane on History, showing `plays`, the plays
    /// of the person with member id `person` when one is picked, and a
    /// track's menu open at `menuAt` when it is given.
    private static func historyWindow(
        plays: [BridgeHistoryPlay],
        person: String? = nil,
        menuAt: CGPoint? = nil
    ) -> ShotStage {
        let uiStore = UiStore()
        uiStore.openSidePane(.history)
        uiStore.showHistory(of: person)
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 6,
            history: plays,
            historyPeople: [(anaMemberId, "Ana"), (benMemberId, "Ben")]
        )
        let history = HistoryStore(library: backing.library, onError: { _ in })
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(),
            images: images,
            history: history,
            size: CGSize(width: 1200, height: 760)
        )
        return ShotStage(
            menuAt.map { AnyView(withTrackMenu(window, at: $0)) }
                ?? AnyView(window),
            images: images
        ) { history.shown != nil }
    }

    /// A play the boards list: its time on `day` days before today, its
    /// track and whose it is.
    private struct BoardPlay {
        let daysAgo: Int
        let hour: Int
        let minute: Int
        let title: String
        let artists: String
        let album: String
        let ana: Bool
        let seconds: UInt64
    }

    private static let boardPlayList: [BoardPlay] = [
        BoardPlay(
            daysAgo: 0,
            hour: 21,
            minute: 41,
            title: "Harbor Lights",
            artists: "Mara Quill",
            album: "Low Tide Hours",
            ana: true,
            seconds: 272
        ),
        BoardPlay(
            daysAgo: 0,
            hour: 21,
            minute: 37,
            title: "Copper Sky",
            artists: "Odile Fen",
            album: "Copper Sky",
            ana: false,
            seconds: 238
        ),
        BoardPlay(
            daysAgo: 0,
            hour: 21,
            minute: 32,
            title: "Night Ferry",
            artists: "Mara Quill",
            album: "Low Tide Hours",
            ana: true,
            seconds: 276
        ),
        BoardPlay(
            daysAgo: 1,
            hour: 22,
            minute: 14,
            title: "Small Hours",
            artists: "Tomas Brell",
            album: "Small Hours",
            ana: false,
            seconds: 370
        ),
        BoardPlay(
            daysAgo: 1,
            hour: 22,
            minute: 8,
            title: "Paper Lanterns",
            artists: "The Cold Assassins",
            album: "Paper Lanterns",
            ana: true,
            seconds: 301
        ),
    ]

    /// The board's plays as core lists them, on the days and at the times
    /// of this Mac's calendar the boards name, so the headings say Today
    /// and Yesterday.
    @MainActor
    static var boardPlays: [BridgeHistoryPlay] {
        let calendar = Calendar.current
        let today = calendar.startOfDay(for: ShotClock.now)
        return boardPlayList.enumerated()
            .map { index, play in
                guard
                    let day = calendar.date(
                        byAdding: .day,
                        value: -play.daysAgo,
                        to: today
                    ),
                    let started = calendar.date(
                        bySettingHour: play.hour,
                        minute: play.minute,
                        second: 0,
                        of: day
                    )
                else {
                    preconditionFailure("the calendar holds every board day")
                }
                let date = calendar.dateComponents(
                    [.year, .month, .day],
                    from: day
                )
                let opensDay =
                    index == 0
                    || boardPlayList[index - 1].daysAgo != play.daysAgo
                return BridgeHistoryPlay(
                    id: "play-\(index)",
                    track: BridgeListedTrack(
                        trackId: "track-\(index)",
                        display: BridgeTrackDisplay(
                            title: play.title,
                            artistLine: .named(play.artists),
                            albumId: "album-\(play.album)",
                            releaseId: "release-\(play.album)",
                            albumTitle: play.album,
                            coverImage: BridgeImageRef(
                                id: play.album,
                                version: "1",
                                imageType: .cover
                            )
                        ),
                        durationClock: BridgeDurationClock.length(
                            ms: play.seconds * 1000
                        ),
                        durationMs: play.seconds * 1000,
                        // The boards rate the first play five stars.
                        rating: .stars(mine: index == 0 ? .five : nil)
                    ),
                    startedAt: Int64(started.timeIntervalSince1970 * 1000),
                    playedOn: BridgeDay(
                        year: Int32(date.year ?? 0),
                        month: UInt8(date.month ?? 0),
                        day: UInt8(date.day ?? 0)
                    ),
                    opensDay: opensDay,
                    member: BridgeMemberRef(
                        member: play.ana ? anaMemberId : benMemberId,
                        name: play.ana ? "Ana" : "Ben",
                        initials: play.ana ? "A" : "B",
                        avatarVersion: nil
                    )
                )
            }
    }
}
