import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosQueueSection`: a heading alone, with its Clear button, and with
    /// the shuffle switch off and on.
    static let iosQueueSectionScenes: [ShotScene] = [
        component("ios.component.queue-section.default") {
            IosQueueSection(Text("Playing from"))
        },
        component("ios.component.queue-section.clear") {
            IosQueueSection(
                Text("Playing from"),
                clear: (label: Text("Clear playing from"), action: {})
            )
        },
        component("ios.component.queue-section.shuffle-off") {
            IosQueueSection(Text("Playing from"), shuffle: (isOn: false, set: { _ in }))
        },
        component("ios.component.queue-section.shuffle-on") {
            IosQueueSection(Text("Playing from"), shuffle: (isOn: true, set: { _ in }))
        },
    ]
}
