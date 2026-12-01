import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosTransferLine` of a counted batch 30% along, plain, with a bar
    /// that moves, with Pause, paused with Resume, and one that opens a
    /// screen.
    static let iosTransferLineScenes: [ShotScene] = [
        component("ios.component.transfer-line.default") {
            pinningLine(share: 0.3)
        },
        component("ios.component.transfer-line.moving") {
            pinningLine(share: nil)
        },
        component("ios.component.transfer-line.pausable") {
            pinningLine(share: 0.3, pause: IosTransferPause(paused: false) {})
        },
        component("ios.component.transfer-line.paused") {
            pinningLine(share: 0.3, pause: IosTransferPause(paused: true) {})
        },
        component("ios.component.transfer-line.opens") {
            pinningLine(share: 0.3, onOpen: {})
        },
    ]

    /// The pinning line of two of five releases, its bar `share` along, or
    /// moving with none.
    private static func pinningLine(
        share: Double?,
        pause: IosTransferPause? = nil,
        onOpen: (() -> Void)? = nil
    ) -> IosTransferLine {
        IosTransferLine(
            label: localizedCoreString("core.activity.pinning"),
            progress: .counted(
                count: BridgeTransferBatch(done: 2, total: 5).text,
                bar: transferBar(share),
                pause: pause
            ),
            onOpen: onOpen
        )
    }

    /// A transfer's bar that holds `share` of its batch done, or moves with
    /// none.
    static func transferBar(_ share: Double?) -> LatestSource<Double> {
        let bar = LatestStream<Double>.written()
        if let share {
            bar.set(share)
        }
        return bar.stream.source(for: "")
    }
}
