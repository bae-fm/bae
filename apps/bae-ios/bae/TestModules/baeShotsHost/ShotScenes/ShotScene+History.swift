import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosPlayback
@testable import ShotsHarness

extension ShotScene {
    /// History (`ios.history.page.`), opened from Albums: no plays at all, and no
    /// plays from Ben, as the boards draw it. No scene takes the board of
    /// Ana's and Ben's plays, `ios.history.page`, yet.
    static let historyScenes: [ShotScene] = [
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
    private static func historyScreen(person: String? = nil) -> ShotStage {
        let shot = ShotLibrary()
        let people = [(anaMemberId, "Ana"), (benMemberId, "Ben")]
        // An empty History shows no row, so its screen never reads the rows
        // the scene could wait for.
        let list = BridgeListQueries.fixed(
            [BridgeHistoryPlay](),
            answers: shot.answers,
            extra: .library(historyMenu(people, person: person))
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
