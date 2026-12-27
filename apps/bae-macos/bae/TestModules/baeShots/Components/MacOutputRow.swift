import BaeKit
import BaeKitStore
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    /// `MacOutputRow`: an export that waits, one that runs, one that failed,
    /// and a save that waits.
    public static let macOutputRowScenes: [ShotScene] = [
        outputRow(
            "mac.component.output-row.queued",
            state: .queued,
            height: 90
        ),
        outputRow(
            "mac.component.output-row.exporting",
            state: .active,
            height: 90
        ),
        outputRow(
            "mac.component.output-row.failed",
            state: .failed(
                error: .Diagnostic(
                    category: .export,
                    detail: "The destination folder is not writable."
                )
            ),
            height: 150
        ),
        outputRow(
            "mac.component.output-row.save",
            state: .queued,
            kind: .save(presetName: "FLAC"),
            height: 90
        ),
    ]

    private static func outputRow(
        _ id: String,
        state: BridgeOutputState,
        kind: BridgeOutputKind = .export,
        height: CGFloat
    ) -> ShotScene {
        component(
            id,
            width: 440,
            height: height
        ) {
            MacOutputRow(
                op: BridgeOutputOp(
                    releaseId: "rel-glass-harbor",
                    targetDir: "/Music/Exports",
                    fileCount: 9,
                    totalSize: 356_000_000,
                    release: BridgeQueuedRelease(title: "Glass Harbor"),
                    createdAt: 0,
                    state: state,
                    kind: kind
                ),
                now: Date(timeIntervalSince1970: 60),
                percent: LatestStream<UInt8>
                    .exportPercents(holding: ["rel-glass-harbor": 62])
                    .source(for: "rel-glass-harbor"),
                onCancel: {}
            )
        }
    }
}
