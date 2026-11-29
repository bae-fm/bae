import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosTransferLine` of a counted batch 30% along, with Pause, and
    /// paused, with Resume.
    static let iosTransferLineScenes: [ShotScene] = [
        component("ios.component.transfer-line.pausable") {
            pinningLine(paused: false)
        },
        component("ios.component.transfer-line.paused") {
            pinningLine(paused: true)
        },
    ]

    /// The pinning line of two of five releases, its bar 30% along.
    private static func pinningLine(paused: Bool) -> IosTransferLine {
        IosTransferLine(
            label: localizedCoreString("core.activity.pinning"),
            progress: .counted(
                count: BridgeTransferBatch(done: 2, total: 5).text,
                bar: transferBar(0.3),
                pause: IosTransferPause(paused: paused) {}
            )
        )
    }

    /// A transfer's bar that holds `share` of its batch done.
    static func transferBar(_ share: Double) -> LatestSource<Double> {
        let bar = LatestStream<Double>.written()
        bar.set(share)
        return bar.stream.source(for: "")
    }
}
