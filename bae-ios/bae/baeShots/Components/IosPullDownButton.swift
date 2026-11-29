import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosPullDownButton`, closed, showing its choice.
    static let iosPullDownButtonScenes: [ShotScene] = [
        component("ios.component.pull-down-button.default") {
            IosPullDownButton(Text("Everyone")) {
                Button("Everyone") {}
                Button("Ana") {}
                Button("Ben") {}
            }
        }
    ]
}
