import BaeKit
import BaeKitServices
import SwiftUI

@testable import BaeKitStore
@testable import IosPlayback
@testable import ShotsHarness

extension ShotScene {
    /// History (`ios.history.page`), opened from Albums: Ana's and Ben's plays
    /// under Today and Yesterday, no plays at all, and no plays from Ben, as
    /// the boards draw it.
    static let historyScenes: [ShotScene] = [
        ShotScene(id: "ios.history.page") {
            historyScreen(plays: boardPlays)
        },
        ShotScene(
            id: "ios.history.page.track-menu",
            touches: [.hold("9:37\u{202F}PM, Copper Sky, Odile Fen, Copper Sky, Ben, 3:58")]
        ) {
            historyScreen(plays: boardPlays)
        },
        ShotScene(id: "ios.history.page.empty") {
            historyScreen()
        },
        ShotScene(id: "ios.history.page.none-from-person") {
            historyScreen(person: benMemberId)
        },
    ]

    private static let anaMemberId = "member-ana"
    private static let benMemberId = "member-ben"

    /// History, opened from Albums, with no plays, under the pull-down's
    /// choice of the person with member id `person` when one is picked. Its
    /// pull-down offers Ana and Ben.
    private static func historyScreen(
        person: String? = nil,
        plays: [BridgeHistoryPlay] = []
    ) -> ShotStage {
        let shot = ShotLibrary()
        let people = [(anaMemberId, "Ana"), (benMemberId, "Ben")]
        // An empty History shows no row, so its screen never reads the rows
        // the scene could wait for.
        let list = shot.awaited(
            BridgeListQueries.fixed(
                plays,
                answers: shot.answers,
                extra: .library(historyMenu(people, person: person))
            )
        )
        let canCreate = PulledValues.fixed(true)
        let addTargets = PulledValues.fixed(BoardPlaylists.addTargets)
        shot.library = Library(
            historyList: { _ in list },
            playlistReads: PlaylistReads(
                playlistAddTargets: { addTargets },
                canCreatePlaylist: { canCreate }
            )
        )
        return shot.stage(IosHistoryPage(back: Text("Albums")))
    }

    /// The plays the board lists, Ana's and Ben's, newest first: three
    /// today and two yesterday, as the shots' clock reads the days.
    private static var boardPlays: [BridgeHistoryPlay] {
        let ana = BridgeMemberRef(
            member: anaMemberId,
            name: "Ana",
            initials: "A",
            avatarVersion: nil
        )
        let ben = BridgeMemberRef(
            member: benMemberId,
            name: "Ben",
            initials: "B",
            avatarVersion: nil
        )
        let calendar = Calendar.current
        let today = BaeShotLook.clock
        let yesterday = calendar.date(byAdding: .day, value: -1, to: today) ?? today
        let rows = [
            BoardPlay(today, 21, 41, "Harbor Lights", "Mara Quill", "Low Tide Hours", 4, 32, ana),
            BoardPlay(today, 21, 37, "Copper Sky", "Odile Fen", "Copper Sky", 3, 58, ben),
            BoardPlay(today, 21, 32, "Night Ferry", "Mara Quill", "Low Tide Hours", 4, 36, ana),
            BoardPlay(yesterday, 22, 14, "Small Hours", "Tomas Brell", "Small Hours", 6, 10, ben),
            BoardPlay(
                yesterday,
                22,
                8,
                "Paper Lanterns",
                "The Cold Assassins",
                "Paper Lanterns",
                5,
                1,
                ana
            ),
        ]
        var previous: BridgeDay?
        return rows.enumerated()
            .map { index, row in
                let parts = calendar.dateComponents([.year, .month, .day], from: row.date)
                let day = BridgeDay(
                    year: Int32(parts.year ?? 0),
                    month: UInt8(parts.month ?? 0),
                    day: UInt8(parts.day ?? 0)
                )
                defer { previous = day }
                let began =
                    calendar.date(
                        bySettingHour: row.hour,
                        minute: row.minute,
                        second: 0,
                        of: row.date
                    ) ?? row.date
                return BridgeHistoryPlay(
                    id: "play-\(index)",
                    track: BridgeListedTrack(
                        trackId: BoardLibrary.id("\(row.album) \(row.title)"),
                        display: BridgeTrackDisplay(
                            title: row.title,
                            artistLine: .named(row.artist),
                            albumId: BoardLibrary.id(row.album),
                            releaseId: BoardLibrary.id("\(row.album) release"),
                            albumTitle: row.album,
                            coverImage: BoardArtwork.ref(row.album)
                        ),
                        durationClock: BoardLibrary.clock(row.minutes, row.seconds),
                        durationMs: (UInt64(row.minutes) * 60 + UInt64(row.seconds)) * 1_000,
                        rating: .hidden
                    ),
                    startedAt: Int64(began.timeIntervalSince1970 * 1000),
                    playedOn: day,
                    opensDay: day != previous,
                    member: row.member
                )
            }
    }

    /// One play as the board lists it: the day and clock time it began, the
    /// track, and whose it is.
    private struct BoardPlay {
        let date: Date
        let hour: Int
        let minute: Int
        let title: String
        let artist: String
        let album: String
        let minutes: UInt32
        let seconds: UInt32
        let member: BridgeMemberRef

        init(
            _ date: Date,
            _ hour: Int,
            _ minute: Int,
            _ title: String,
            _ artist: String,
            _ album: String,
            _ minutes: UInt32,
            _ seconds: UInt32,
            _ member: BridgeMemberRef
        ) {
            self.date = date
            self.hour = hour
            self.minute = minute
            self.title = title
            self.artist = artist
            self.album = album
            self.minutes = minutes
            self.seconds = seconds
            self.member = member
        }
    }

    /// History's menu of whose plays as core counts it under `person`:
    /// `people` in their order, and whose plays it shows.
    private static func historyMenu(
        _ people: [(id: String, name: String)],
        person: String?
    ) -> BridgeListCountExtra {
        let shown: BridgeHistoryShown =
            if let name = people.first(where: { $0.id == person })?.name {
                .member(name: name)
            }
            else {
                .everyone
            }
        return .history(
            members: people.map {
                BridgeHistoryMember(member: $0.id, name: $0.name, chosen: $0.id == person)
            },
            shown: shown
        )
    }
}
