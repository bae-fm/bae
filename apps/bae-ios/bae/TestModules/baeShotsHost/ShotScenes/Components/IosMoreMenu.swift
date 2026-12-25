import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosMoreMenu` at the end of a row, closed, and open on its items,
    /// which the scene taps it to show. The off row has no scene: the
    /// button takes no `off`.
    static var iosMoreMenuScenes: [ShotScene] {
        [
            component("ios.component.more-menu.closed") {
                menuRow()
            },
            ShotScene(id: "ios.component.more-menu.open", frame: .component, touches: "More") {
                ShotStage(menuRow())
            },
        ]
    }

    /// Home music's row, ending in the preview's More menu.
    private static func menuRow() -> some View {
        IosList {
            IosRow(Text("Home music"), press: .runs {}) {
                IosMoreMenu {
                    Button("Details") {}
                    Button("Copy invite") {}
                    Divider()
                    Button("Remove from this iPhone") {}
                }
            }
        }
    }
}
