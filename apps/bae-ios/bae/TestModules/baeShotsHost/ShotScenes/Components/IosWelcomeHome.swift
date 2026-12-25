import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosWelcomeHome` on a screen of its own, between the status bar and
    /// the home indicator: over the preview's libraries, as each of their
    /// states lists them; over them and a slot; on an iPhone with no
    /// library; and with Home music's menu open, which the scene taps its
    /// More button to show.
    static var iosWelcomeHomeScenes: [ShotScene] {
        [
            home("ios.component.welcome-home.libraries", .resting),
            ShotScene(id: "ios.component.welcome-home.empty", frame: .component) {
                ShotStage(
                    asScreen: IosScreen {
                        IosWelcomeHome(
                            empty: IosWelcomeActions(onScanCode: {}, onEnterCode: {})
                        )
                    }
                )
            },
            ShotScene(id: "ios.component.welcome-home.children", frame: .component) {
                ShotStage(
                    asScreen: IosScreen {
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
            home(
                "ios.component.welcome-home.menu-open",
                .resting,
                touches: "Options for Home music"
            ),
        ]
    }

    /// The states the preview lists the libraries in: at rest; while Home
    /// music is removed; with a library whose name can't be read; and with
    /// an unfinished join that can't be read.
    private enum WelcomeLibraries {
        case resting
        case removing
        case unreadable
        case damagedJoin
    }

    private static func home(
        _ id: String,
        _ state: WelcomeLibraries,
        touches: ShotTouches = []
    ) -> ShotScene {
        ShotScene(id: id, frame: .component, touches: touches) {
            ShotStage(
                asScreen: IosScreen {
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
                        IosMoreMenu(label: Text("Options for Home music")) {
                            Button("Details…") {}
                            Button("Remove…") {}
                        }
                    }
                }
                IosRow(Text("Odile’s records"), press: .runs {}, off: removing) {
                    IosMoreMenu(label: Text("Options for Odile’s records")) {
                        Button("Remove…") {}
                    }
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
