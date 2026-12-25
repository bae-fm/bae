import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPinsAtOnce` across 402 points with three chosen: up to eight, the most core allows, and
    /// up to a limit of four.
    static var iosPinsAtOnceScenes: [ShotScene] {
        [
            component("ios.component.pins-at-once.three-at-once") {
                pinsAtOnce(limit: 8)
            },
            component("ios.component.pins-at-once.limit") {
                pinsAtOnce(limit: 4)
            },
        ]
    }

    private static func pinsAtOnce(limit: UInt32) -> some View {
        IosPinsAtOnce(selected: 3, limit: limit) { _ in }
            .frame(width: 402)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}
