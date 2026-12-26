import BaeKit
import FakeCore
import Foundation
import Testing

@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeStorageTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The footer's upload queue. Spec §4.2: the queue offers Resume only while the
/// person paused it.
extension StorageManagerActionTests {
    @Test("Pause in the footer pauses uploads")
    func pausesUploads() async throws {
        try await StorageManagerFixture.open(
            uploadQueue: BridgeUploadQueueRun(wait: nil, paused: false)
        ) { run, _ in
            try await run.settled("the footer to show the upload queue") {
                try run.element(named: "Pause uploads", as: .button) != nil
            }
            let over = try await run.overBudget(
                .storageManager(.pauseUploads),
                settling: "the footer to take the paused queue",
                until: { !run.calls("setSyncPaused").isEmpty }
            ) {
                try run.pressElement { $0 == "Pause uploads" }
                try await run.settled("the pause to reach core") {
                    !run.calls("setSyncPaused").isEmpty
                }
                run.app.handle.fakeTransfers.storage.deliverUploadQueue(
                    BridgeUploadQueueRun(wait: .paused, paused: true)
                )
            }
            #expect(run.calls("setSyncPaused") == ["true"])
            #expect(try run.texts().contains { $0.text == "Paused" })
            #expect(
                try run.element(named: "Resume uploads", as: .button) != nil
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Resume in the footer resumes uploads the person paused")
    func resumesUploads() async throws {
        try await StorageManagerFixture.open(
            uploadQueue: BridgeUploadQueueRun(wait: .paused, paused: true)
        ) { run, _ in
            try await run.settled("the footer to show the upload queue") {
                try run.element(named: "Resume uploads", as: .button) != nil
            }
            let over = try await run.overBudget(
                .storageManager(.resumeUploads),
                settling: "the footer to take the resumed queue",
                until: { !run.calls("setSyncPaused").isEmpty }
            ) {
                try run.pressElement { $0 == "Resume uploads" }
                try await run.settled("the resume to reach core") {
                    !run.calls("setSyncPaused").isEmpty
                }
                run.app.handle.fakeTransfers.storage.deliverUploadQueue(
                    BridgeUploadQueueRun(wait: nil, paused: false)
                )
            }
            #expect(run.calls("setSyncPaused") == ["false"])
            #expect(try !run.texts().contains { $0.text == "Paused" })
            #expect(
                try run.element(named: "Pause uploads", as: .button) != nil
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

/// What the footer says of the transfer queues.
extension StorageManagerActionTests {
    private static let running = BridgeUploadQueueRun(wait: nil, paused: false)

    @Test("A new rate runs no view, and a held queue its own part alone")
    func aNewRateRendersOneLeafAndAChangedQueueOneRow() async throws {
        try await StorageManagerFixture.open(uploadQueue: Self.running) {
            run,
            _ in
            run.app.handle.fakeTransfers.storage.deliverDownloadQueue(
                BridgeReleaseQueueRun(wait: nil, paused: false, active: nil)
            )
            try await run.settled()
            let total = try #require(
                run.app.handle.fakeTransfers.outbox.value
            )
            .total
            let content = try #require(run.window.contentView)
            let rates = {
                SnapshotTestSupport.descendants(of: content)
                    .compactMap { ($0 as? StreamLabelNSView)?.stringValue }
            }
            total.owe(Self.totalRate(6_400_000))
            try await run.settled("the first rate") {
                rates().contains("6.4 MB/s")
            }

            let overRate = try await run.overBudget(
                .storageManager(.showUploadRate),
                settling: "the new rate",
                until: { rates().contains("7.2 MB/s") }
            ) {
                total.owe(Self.totalRate(7_200_000))
            }
            #expect(run.viewWork.allWork.values.allSatisfy { $0.bodies == 0 })
            #expect(overRate.isEmpty, "\(overRate.joined(separator: "\n"))")

            let overHold = try await run.overBudget(
                .storageManager(.holdUploads),
                settling: "the footer to take the held queue",
                until: { true }
            ) {
                run.app.handle.fakeTransfers.storage.deliverUploadQueue(
                    BridgeUploadQueueRun(wait: .offline, paused: false)
                )
            }
            // The uploads' part runs once, and the downloads' part not at all.
            let parts = run.viewWork.allWork.filter {
                $0.key.hasPrefix("MacTransferQueueRate")
            }
            #expect(parts.values.map(\.bodies).reduce(0, +) == 1, "\(parts)")
            #expect(try run.lists("Waiting for network"))
            #expect(overHold.isEmpty, "\(overHold.joined(separator: "\n"))")
        }
    }

    private static func totalRate(_ bytesPerSecond: UInt64)
        -> [BridgeTransfersFastValueChange]
    {
        [
            BridgeTransfersFastValueChange(
                key: Data(),
                value: .uploadTotal(
                    transfer: BridgeUploadTransfer(
                        bar: nil,
                        throughputBps: bytesPerSecond
                    )
                )
            )
        ]
    }

    @Test("A pause that core refuses shows why, and still offers the pause")
    func aRefusedPauseReachesTheHandlerForErrors() async throws {
        try await StorageManagerFixture.open(uploadQueue: Self.running) {
            run,
            _ in
            try await run.withKeyFocus {
                run.app.handle.fakeSync.setSyncPausedError.change {
                    $0 = .Diagnostic(
                        category: .config,
                        detail: "The library is closing."
                    )
                }
                let over = try await run.overBudget(
                    .storageManager(.refusePause),
                    settling: "the error alert to open",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try run.pressElement { $0 == "Pause uploads" }
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try await run.closeAlert(
                    saying: "Something went wrong with your settings."
                )
                #expect(run.calls("setSyncPaused") == ["true"])
                #expect(
                    try run.element(named: "Pause uploads", as: .button)
                        != nil
                )
            }
        }
    }

    @Test("VoiceOver reads the footer's summary, queues and pauses")
    func footerNamesItsPartsAndPauses() async throws {
        try await StorageManagerFixture.open(uploadQueue: Self.running) {
            run,
            _ in
            run.app.handle.fakeTransfers.storage.deliverDownloadQueue(
                BridgeReleaseQueueRun(wait: nil, paused: false, active: nil)
            )
            try await run.settled("the footer to show the download queue") {
                try run.element(named: "Pause downloads", as: .button) != nil
            }
            #expect(try run.lists("4 releases · Total: 330 MB"))
            let words = try run.windowWords()
            #expect(words.contains("Uploads"), "\(words)")
            #expect(words.contains("Downloads"), "\(words)")
            #expect(
                try run.element(named: "Pause uploads", as: .button) != nil
            )
        }
    }

    @Test("Uploads a stopped sync holds read Paused and offer Pause")
    func uploadsHeldByAStoppedSyncReadPausedAndOfferPause() async throws {
        try await StorageManagerFixture.open(
            uploadQueue: BridgeUploadQueueRun(wait: .paused, paused: false)
        ) { run, _ in
            try await run.settled("the footer to show the upload queue") {
                try run.element(named: "Pause uploads", as: .button) != nil
            }
            #expect(try run.lists("Paused"))
            #expect(
                try run.element(named: "Resume uploads", as: .button) == nil
            )
            #expect(
                try run.element(named: "Pause downloads", as: .button) == nil
            )
        }
    }
}
