import BaeKit
import BaeKitStore
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosTransferLine` of Syncing changes 60% along, then of a counted batch
    /// 30% along, plain, with a bar
    /// that moves, with Pause, paused with Resume, one that opens a
    /// screen, and one that opens a screen and pauses.
    static let iosTransferLineScenes: [ShotScene] = [
        component("ios.component.transfer-line.syncing-counted") {
            IosTransferLine(
                label: localizedCoreString("core.activity.syncing"),
                progress: .followed(bar: transferBar(0.6))
            )
        },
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
        component("ios.component.transfer-line.opens-and-pauses") {
            pinningLine(share: 0.3, pause: IosTransferPause(paused: false) {}, onOpen: {})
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
        LatestStream.activityBars(holding: share.map { [.pins: $0] } ?? [:])
            .source(for: BridgeActivityLine.pins.streamKey())
    }
}
