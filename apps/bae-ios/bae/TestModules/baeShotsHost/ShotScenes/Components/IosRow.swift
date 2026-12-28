import BaeKit
import BaeKitViews
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosRow`, alone in an `IosList`: each of its parts, presses, looks and
    /// tones.
    static let iosRowScenes: [ShotScene] = [
        row("ios.component.row.opens") {
            IosRow(Text("Sync"), press: .opens {})
        },
        row("ios.component.row.value") {
            IosRow(Text("Sync"), value: Text("On this iPhone"), press: .opens {})
        },
        row("ios.component.row.long-value") {
            IosRow(
                Text("Sync"),
                wrappingValue: Text(
                    verbatim:
                        "Synced with the Mac in the study, the laptop in the kitchen, the phone in the hall, the tablet in the bedroom, the television in the living room and the computer at the office a moment ago"
                )
            )
        },
        row("ios.component.row.value-success") {
            IosRow(Text("Sync"), value: Text("On this iPhone"), tone: .success)
        },
        row("ios.component.row.value-warning") {
            IosRow(Text("Sync"), value: Text("On this iPhone"), tone: .warning)
        },
        row("ios.component.row.value-danger") {
            IosRow(Text("Sync"), value: Text("On this iPhone"), tone: .danger)
        },
        row("ios.component.row.subtitle") {
            IosRow(
                Text("Sync"),
                subtitle: Text("On this iPhone"),
                press: .opens {}
            )
        },
        row("ios.component.row.switch") {
            IosRow(Text("Sync")) {
                IosSwitch(Text("Sync"), isOn: true, set: LatestAction { _ in })
            }
        },
        row("ios.component.row.icon") {
            IosRow(
                Text("Sync"),
                look: .action,
                lead: .symbol("plus"),
                press: .runs {}
            )
        },
        row("ios.component.row.action") {
            IosRow(Text("Sync"), look: .action, press: .runs {})
        },
        row("ios.component.row.destructive") {
            IosRow(Text("Sync"), look: .destructive, press: .runs {})
        },
        row("ios.component.row.button") {
            IosRow(Text("Sync"), press: .runs {})
        },
        row("ios.component.row.avatar") {
            IosRow(
                Text("Sync"),
                lead: .avatar(initials: "S", picture: nil),
                press: .opens {}
            )
        },
        pictured("ios.component.row.avatar-picture") {
            IosList {
                IosRow(
                    Text("Sync"),
                    lead: .avatar(initials: "S", picture: (person: "Ines Hart", version: "1")),
                    press: .opens {}
                )
            }
        },
        row("ios.component.row.tag") {
            IosRow(Text("Sync"), tag: Text("Invited"), press: .opens {})
        },
        row("ios.component.row.checked") {
            IosRow(Text("Sync"), press: .chooses(isChosen: true) {})
        },
        row("ios.component.row.off") {
            IosRow(Text("Sync"), press: .opens {}, off: true)
        },
    ]

    /// The component scene `id`, which draws `row` in a list of its own.
    private static func row<Row: View>(
        _ id: String,
        _ row: @escaping @MainActor () -> Row
    ) -> ShotScene {
        component(id) { IosList { row() } }
    }
}
