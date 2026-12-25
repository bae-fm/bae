import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import ShotsHarness
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What each row of the inspector's file list says and shows. Spec §9.2: a
/// file shows whether it is waiting or moving, a moving file shows its byte
/// progress, and pointing at a file that waits on a reason shows why.
extension StorageInspectorTests {
    @Test("A waiting file's help tag says why it waits")
    func aFileRowDescribesWhyItWaits() async throws {
        let reason = "core.pending.reason.storage"
        let waiting = Self.listed(
            "one",
            upload: BridgeFileUpload(
                fileId: "one",
                state: .waiting,
                pending: BridgePendingWait(
                    reason: BridgePendingReason(
                        key: reason,
                        detail: nil,
                        causes: []
                    )
                )
            )
        )
        let stopped = Self.listed("two", problem: .originalChanged)
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                run.app.handle.fakeTransfers.deliverStorageInspector(
                    Self.inspector(files: [waiting, stopped]),
                    of: StorageManagerFixture.local.id
                )
                try #require(HostedInput.focus(table, in: run.window))
                let over = try await run.overBudget(
                    .storageManager(.selectReleaseWithStalledFiles),
                    settling: "the inspector to list the files",
                    until: {
                        try run.nodes()
                            .contains {
                                run.names($0)
                                    .contains {
                                        $0.contains(stopped.originalFilename)
                                    }
                            }
                    }
                ) {
                    try HostedInput.click(row: 0, in: table)
                }
                #expect(
                    try Self.help(ofRow: waiting, in: run)
                        == localizedCoreString(reason)
                )
                #expect(try Self.help(ofRow: stopped, in: run).isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A new share of one file's upload moves that file's ring alone")
    func aPushedShareRendersThatRingAlone() async throws {
        let sent = ["one", "two"]
            .map {
                Self.listed(
                    $0,
                    upload: BridgeFileUpload(
                        fileId: $0,
                        state: .uploading,
                        pending: nil
                    )
                )
            }
        let files = sent + [Self.listed("three")]
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                run.app.handle.fakeTransfers.deliverStorageInspector(
                    Self.inspector(files: files),
                    of: StorageManagerFixture.local.id
                )
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the inspector to show both rings") {
                    try Self.rings(in: run).count == 2
                }
                let shares = try #require(
                    run.app.handle.fakeTransfers.uploadFileShares.value
                )
                shares.owe(Self.share(0.25, ofFile: "one"))
                try await run.settled()

                let over = try await run.overBudget(
                    .storageManager(.takeFileShare)
                ) {
                    shares.owe(Self.share(0.75, ofFile: "one"))
                }

                #expect(
                    try Self.rings(in: run).map(Self.filled) == [0.75, 0]
                )
                #expect(
                    run.viewWork.allWork
                        .filter { $0.value.count(of: .body) > 0 }
                        .keys.sorted() == []
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// What a screen reader reads as the help tag of the row of `file`, whose
    /// name may start with what its mark says; empty when it reads none.
    private static func help(
        ofRow file: BridgeStorageInspectorFile,
        in run: HarnessWindow
    ) throws -> String {
        let row = try #require(
            run.processElements(of: .button)
                .first {
                    $0.names.contains { $0.contains(file.originalFilename) }
                },
            "the list shows no row of \(file.originalFilename)"
        )
        return try #require(
            row.object.value(forKey: "accessibilityHelp") as? String
        )
    }

    /// The rings of the files being sent, from top to bottom.
    private static func rings(in run: HarnessWindow) throws
        -> [TransferRingNSView]
    {
        let content = try #require(run.window.contentView)
        return SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? TransferRingNSView }
            .sorted {
                $0.convert($0.bounds, to: nil).midY
                    > $1.convert($1.bounds, to: nil).midY
            }
    }

    /// How far round `ring` is filled.
    private static func filled(_ ring: TransferRingNSView) -> CGFloat? {
        ring.layer?.sublayers?.compactMap { $0 as? CAShapeLayer }.last?
            .strokeEnd
    }

    private static func share(_ fraction: Double, ofFile id: String)
        -> [BridgeTransfersFastValueChange]
    {
        [.init(key: Data(id.utf8), value: .fileShare(fraction: fraction))]
    }

    /// A file of the inspector's list, at rest unless `upload` or `problem`
    /// says otherwise.
    private static func listed(
        _ id: String,
        upload: BridgeFileUpload? = nil,
        problem: BridgeFileProblem? = nil
    ) -> BridgeStorageInspectorFile {
        BridgeStorageInspectorFile(
            id: id,
            originalFilename: "\(id).flac",
            fileSize: 34_100_000,
            upload: upload,
            download: nil,
            problem: problem
        )
    }
}
