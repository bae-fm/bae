import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosMoreMenu`, closed, at the end of a row.
    static let iosMoreMenuScenes: [ShotScene] = [
        component("ios.component.more-menu.closed") {
            IosList {
                IosRow(Text("Home music"), press: .runs {}) {
                    IosMoreMenu {
                        Button("Details") {}
                    }
                }
            }
        }
    ]
}
