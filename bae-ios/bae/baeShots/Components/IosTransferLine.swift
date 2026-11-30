import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosTransferLine` of a counted batch 30% along, with Pause, paused,
    /// with Resume, and one that opens a screen.
    static let iosTransferLineScenes: [ShotScene] = [
        component("ios.component.transfer-line.pausable") {
            pinningLine(paused: false)
        },
        component("ios.component.transfer-line.paused") {
            pinningLine(paused: true)
        },
        component("ios.component.transfer-line.opens") {
            pinningLine(paused: false, onOpen: {})
        },
    ]

    /// The pinning line of two of five releases, its bar 30% along.
    private static func pinningLine(
        paused: Bool,
        onOpen: (() -> Void)? = nil
    ) -> IosTransferLine {
        IosTransferLine(
            label: localizedCoreString("core.activity.pinning"),
            progress: .counted(
                count: BridgeTransferBatch(done: 2, total: 5).text,
                bar: transferBar(0.3),
                pause: IosTransferPause(paused: paused) {}
            ),
            onOpen: onOpen
        )
    }

    /// A transfer's bar that holds `share` of its batch done.
    static func transferBar(_ share: Double) -> LatestSource<Double> {
        let bar = LatestStream<Double>.written()
        bar.set(share)
        return bar.stream.source(for: "")
    }
}
