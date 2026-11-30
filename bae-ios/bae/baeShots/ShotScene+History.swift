import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// History (`ios.history`), opened from Albums: Ana's and Ben's plays of
    /// today and yesterday, no plays at all, and no plays from Ben, as the
    /// boards draw it.
    static let historyScenes: [ShotScene] = [
        ShotScene(id: "ios.history") {
            historyScreen(plays: boardPlays)
        },
        ShotScene(id: "ios.history.empty") {
            historyScreen(plays: [])
        },
        ShotScene(id: "ios.history.none-from-person") {
            historyScreen(plays: [], person: benMemberId)
        },
    ]

    private static let anaMemberId = "member-ana"
    private static let benMemberId = "member-ben"

    /// History, opened from Albums, listing `plays`, those of the person
    /// with member id `person` when one is picked. Its pull-down offers Ana
    /// and Ben.
    private static func historyScreen(
        plays: [BridgeHistoryPlay],
        person: String? = nil
    ) -> ShotStage {
        let shot = ShotLibrary()
        let people = [(anaMemberId, "Ana"), (benMemberId, "Ben")]
        let list = shot.awaited(
            BridgeListQueries.fixed(
                plays.filter { person == nil || $0.person.person == person },
                answers: shot.answers,
                extra: historyMenu(people, person: person)
            )
        )
        shot.library = Library(historyList: { _ in list })
        return shot.stage(IosHistory(back: Text("Albums")))
    }

    /// History's menu of whose plays as core counts it under `person`:
    /// `people` in their order, and whose plays it shows.
    private static func historyMenu(
        _ people: [(id: String, name: String)],
        person: String?
    ) -> BridgeListCountExtra {
        let shown: BridgeHistoryShown =
            if let name = people.first(where: { $0.id == person })?.name {
                .person(name: name)
            }
            else {
                .everyone
            }
        return .history(
            people: people.map {
                BridgeHistoryPerson(person: $0.id, name: $0.name, chosen: $0.id == person)
            },
            shown: shown
        )
    }

    /// A play the boards list: its time `daysAgo` days before today, its
    /// track and whose it is.
    private struct BoardPlay {
        let daysAgo: Int
        let hour: Int
        let minute: Int
        let title: String
        let artist: String
        let album: String
        let ana: Bool
    }

    private static let boardPlayList: [BoardPlay] = [
        BoardPlay(
            daysAgo: 0,
            hour: 21,
            minute: 41,
            title: "Harbor Lights",
            artist: "Mara Quill",
            album: "Low Tide Hours",
            ana: true
        ),
        BoardPlay(
            daysAgo: 0,
            hour: 21,
            minute: 37,
            title: "Copper Sky",
            artist: "Odile Fen",
            album: "Copper Sky",
            ana: false
        ),
        BoardPlay(
            daysAgo: 0,
            hour: 21,
            minute: 32,
            title: "Night Ferry",
            artist: "Mara Quill",
            album: "Low Tide Hours",
            ana: true
        ),
        BoardPlay(
            daysAgo: 1,
            hour: 22,
            minute: 14,
            title: "Small Hours",
            artist: "Tomas Brell",
            album: "Small Hours",
            ana: false
        ),
        BoardPlay(
            daysAgo: 1,
            hour: 22,
            minute: 8,
            title: "Paper Lanterns",
            artist: "The Slow Orchards",
            album: "Paper Lanterns",
            ana: true
        ),
    ]

    /// The boards' plays as core lists them, on the days and at the times
    /// of this iPhone's calendar the boards name, so the headings say Today
    /// and Yesterday.
    private static var boardPlays: [BridgeHistoryPlay] {
        let calendar = Calendar.current
        let today = calendar.startOfDay(for: BaeShotLook.clock)
        return boardPlayList.enumerated()
            .map { index, play in
                guard
                    let day = calendar.date(byAdding: .day, value: -play.daysAgo, to: today),
                    let started = calendar.date(
                        bySettingHour: play.hour,
                        minute: play.minute,
                        second: 0,
                        of: day
                    )
                else {
                    preconditionFailure("the calendar holds every board day")
                }
                let date = calendar.dateComponents([.year, .month, .day], from: day)
                let opensDay =
                    index == 0 || boardPlayList[index - 1].daysAgo != play.daysAgo
                return BridgeHistoryPlay(
                    id: "play-\(index)",
                    title: play.title,
                    artistLine: .named(play.artist),
                    cover: BoardArtwork.ref(play.album),
                    startedAt: Int64(started.timeIntervalSince1970 * 1000),
                    playedOn: BridgeDay(
                        year: Int32(date.year ?? 0),
                        month: UInt8(date.month ?? 0),
                        day: UInt8(date.day ?? 0)
                    ),
                    opensDay: opensDay,
                    person: BridgePersonRef(
                        person: play.ana ? anaMemberId : benMemberId,
                        name: play.ana ? "Ana" : "Ben",
                        initials: play.ana ? "A" : "B",
                        avatarVersion: nil
                    )
                )
            }
    }
}
