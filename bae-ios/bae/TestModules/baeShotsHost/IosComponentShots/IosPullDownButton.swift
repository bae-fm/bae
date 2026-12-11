import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPullDownButton`, closed, showing its choice.
    static let iosPullDownButtonScenes: [ShotScene] = [
        component("ios.component.pull-down-button.default") {
            IosPullDownButton(Text("Everyone")) {
                Button("Everyone") {}
                Button("Ana") {}
                Button("Ben") {}
            }
        },
        component("ios.component.pull-down-button.tinted") {
            IosPullDownButton(Text("Everyone"), tinted: true) {
                Button("Everyone") {}
                Button("Ana") {}
                Button("Ben") {}
            }
        },
    ]
}
