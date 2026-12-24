import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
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
                run.app.handle.fakeTransfers.deliverStorageUploadQueue(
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
                run.app.handle.fakeTransfers.deliverStorageUploadQueue(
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
