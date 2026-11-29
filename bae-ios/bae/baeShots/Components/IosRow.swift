import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosRow`, alone in an `IosList`: each of its parts, presses, looks and
    /// tones.
    static let iosRowScenes: [ShotScene] = [
        row("ios.component.row.opens") {
            IosRow(Text("Storage"), press: .opens {})
        },
        row("ios.component.row.value") {
            IosRow(Text("Storage"), value: Text("On this iPhone"), press: .opens {})
        },
        row("ios.component.row.value-success") {
            IosRow(Text("Storage"), value: Text("On this iPhone"), tone: .success)
        },
        row("ios.component.row.value-warning") {
            IosRow(Text("Storage"), value: Text("On this iPhone"), tone: .warning)
        },
        row("ios.component.row.value-danger") {
            IosRow(Text("Storage"), value: Text("On this iPhone"), tone: .danger)
        },
        row("ios.component.row.subtitle") {
            IosRow(
                Text("Storage"),
                subtitle: Text("On this iPhone"),
                press: .opens {}
            )
        },
        row("ios.component.row.switch") {
            IosRow(Text("Storage")) {
                IosSwitch(Text("Storage"), isOn: .constant(true))
            }
        },
        row("ios.component.row.icon") {
            IosRow(
                Text("Storage"),
                look: .action,
                lead: .symbol("plus"),
                press: .runs {}
            )
        },
        row("ios.component.row.action") {
            IosRow(Text("Storage"), look: .action, press: .runs {})
        },
        row("ios.component.row.destructive") {
            IosRow(Text("Storage"), look: .destructive, press: .runs {})
        },
        row("ios.component.row.button") {
            IosRow(Text("Storage"), press: .runs {})
        },
        row("ios.component.row.avatar") {
            IosRow(
                Text("Storage"),
                lead: .avatar(initials: "S", picture: nil),
                press: .opens {}
            )
        },
        ShotScene(id: "ios.component.row.avatar-picture", frame: .component) {
            ShotStage(
                IosList {
                    IosRow(
                        Text("Storage"),
                        lead: .avatar(
                            initials: "S",
                            picture: (person: "storage", version: "1")
                        ),
                        press: .opens {}
                    )
                },
                images: ImageStore(fetchAvatarBytes: { _ in
                    BoardArtwork.gradient(named: "Storage")
                })
            )
        },
        row("ios.component.row.tag") {
            IosRow(Text("Storage"), tag: Text("Invited"), press: .opens {})
        },
        row("ios.component.row.checked") {
            IosRow(Text("Storage"), press: .chooses(isChosen: true) {})
        },
        row("ios.component.row.off") {
            IosRow(Text("Storage"), press: .opens {}, off: true)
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
