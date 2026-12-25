import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import baeTestSupport

/// The export queue's and save formats' calls, on a fake core.
@MainActor
@Suite("Outputs calls", .serialized)
struct OutputsTests {
    private let handle = FakeAppHandle()

    private var outputs: Outputs {
        Outputs(handle: handle, unanswered: nil)
    }

    private let folder = URL(filePath: "/fixture/exports")

    @Test("an export reaches core with its release and folder")
    func enqueueExportReachesTheQueue() async throws {
        let outputs = outputs
        try await handle.line.answering {
            try await outputs.enqueueExport("release-1", folder)
        }
        #expect(
            handle.line.calls.all == [
                RecordedCall("enqueueExport", "release-1, /fixture/exports")
            ]
        )
    }

    @Test(
        "a save of a release reaches core with its release, folder and format"
    )
    func enqueueReleaseSaveReachesTheQueue() async throws {
        let outputs = outputs
        try await handle.line.answering {
            try await outputs.enqueueReleaseSave("release-1", folder, "flac")
        }
        #expect(
            handle.line.calls.all == [
                RecordedCall(
                    "enqueueReleaseSave",
                    "release-1, /fixture/exports, flac"
                )
            ]
        )
    }

    @Test("a pause of the saves and exports reaches core")
    func setOutputsPausedReachesTheQueue() async throws {
        let outputs = outputs
        try await handle.line.answering {
            try await outputs.setOutputsPaused(true)
        }
        #expect(
            handle.line.calls.all == [
                RecordedCall("setOutputsPaused", "true")
            ]
        )
    }

    @Test("the read of one format gives that format")
    func savePresetReadAnswersThePreset() async throws {
        let saving = LibrarySessionSeed.fake.saving
        handle.fakeSettings.startWith(saving)
        let read = try outputs.subscribeSavePreset("flac")

        let preset = try await handle.line.answering {
            try await read.next()
        }

        #expect(preset == saving.savePresets[0])
        try await read.cancel()
    }

    @Test(
        "the read of a save panel's formats gives its rows, and a choice reaches core"
    )
    func saveChoiceReadAnswersTheRows() async throws {
        let saving = LibrarySessionSeed.fake.saving
        handle.fakeSettings.startWith(saving)
        let choice = try outputs.subscribeSaveChoice("flac")

        let rows = try await handle.line.answering {
            try await choice.values.next()
        }

        #expect(
            rows == [
                BridgeSaveChoiceRow(
                    preset: saving.savePresets[0],
                    chosen: true
                )
            ]
        )
        try choice.select("flac")
        #expect(
            handle.line.calls.all.contains(
                RecordedCall("saveChoice.select", "flac")
            )
        )
        try await choice.values.cancel()
    }
}
