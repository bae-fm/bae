import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosWelcomeHome` on a screen of its own, under the status bar: over
    /// the preview's libraries, as each of their states lists them; over
    /// them and a slot; and on an iPhone with no library. The open menu's
    /// row needs a tap, which no scene makes.
    static let iosWelcomeHomeScenes: [ShotScene] = [
        home("ios.component.welcome-home.libraries", .resting),
        ShotScene(id: "ios.component.welcome-home.empty", frame: .component) {
            try ShotStage(
                underStatusBar: IosScreen {
                    IosWelcomeHome(
                        empty: IosWelcomeActions(onScanCode: {}, onEnterCode: {})
                    )
                }
            )
        },
        ShotScene(id: "ios.component.welcome-home.children", frame: .component) {
            try ShotStage(
                underStatusBar: IosScreen {
                    IosWelcomeHome {
                        libraries(.resting)
                    } children: {
                        PreviewSlot("Content")
                    }
                }
            )
        },
        home("ios.component.welcome-home.removing", .removing),
        home("ios.component.welcome-home.unreadable", .unreadable),
        home("ios.component.welcome-home.damaged-join", .damagedJoin),
    ]

    /// The states the preview lists the libraries in: at rest; while Home
    /// music is removed; with a library whose name can't be read; and with
    /// an unfinished join that can't be read.
    private enum WelcomeLibraries {
        case resting
        case removing
        case unreadable
        case damagedJoin
    }

    private static func home(_ id: String, _ state: WelcomeLibraries) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            try ShotStage(
                underStatusBar: IosScreen {
                    IosWelcomeHome {
                        libraries(state)
                    } children: {
                        EmptyView()
                    }
                }
            )
        }
    }

    /// Your libraries as the preview lists them in `state`: Home music and
    /// Odile’s records, each with its More menu, then Add library.
    private static func libraries(_ state: WelcomeLibraries) -> some View {
        let removing = state == .removing
        return IosSection(Text("Your libraries")) {
            IosList {
                if removing {
                    IosRow(Text("Home music"), subtitle: Text("Leaving the library…")) {
                        IosSpinner()
                    }
                }
                else {
                    IosRow(Text("Home music"), press: .runs {}) {
                        IosMoreMenu { Button("Remove…") {} }
                    }
                }
                IosRow(Text("Odile’s records"), press: .runs {}, off: removing) {
                    IosMoreMenu { Button("Remove…") {} }
                }
                if state == .damagedJoin {
                    IosRow(
                        Text("Unfinished join that cannot be read"),
                        subtitle: Text(verbatim: BoardWelcome.unreadableInstallationId)
                    ) {
                        IosButton(Text("Discard…"), kind: .plain) {}
                    }
                }
                if state == .unreadable {
                    IosRow(
                        Text("Library that cannot be read"),
                        subtitle: Text(verbatim: BoardWelcome.nameUnreadable.id)
                    ) {
                        IosButton(Text("Remove…"), kind: .plain) {}
                    }
                }
                IosRow(
                    Text("Add library"),
                    look: .action,
                    lead: .symbol("plus"),
                    press: .runs {},
                    off: removing
                )
            }
        }
    }
}
