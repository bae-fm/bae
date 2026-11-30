import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// History (`ios.history.`), opened from Albums: no plays at all, and no
    /// plays from Ben, as the boards draw it. The board of Ana's and Ben's
    /// plays is named `ios.history`, which no scene id can be, so no scene
    /// takes it.
    static let historyScenes: [ShotScene] = [
        ShotScene(id: "ios.history.empty") {
            historyScreen()
        },
        ShotScene(id: "ios.history.none-from-person") {
            historyScreen(person: benMemberId)
        },
    ]

    private static let anaMemberId = "member-ana"
    private static let benMemberId = "member-ben"

    /// History, opened from Albums, with no plays, under the pull-down's
    /// choice of the person with member id `person` when one is picked. Its
    /// pull-down offers Ana and Ben.
    private static func historyScreen(person: String? = nil) -> ShotStage {
        let shot = ShotLibrary()
        let people = [(anaMemberId, "Ana"), (benMemberId, "Ben")]
        // An empty History shows no row, so its screen never reads the rows
        // the scene could wait for.
        let list = BridgeListQueries.fixed(
            [BridgeHistoryPlay](),
            answers: shot.answers,
            extra: historyMenu(people, person: person)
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
}
