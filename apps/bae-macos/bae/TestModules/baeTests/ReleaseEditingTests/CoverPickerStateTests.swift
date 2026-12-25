import BaeKit
import BaeKitServices
import BaeKitStore
import Testing

@testable import ImportConfirmation
@testable import ShotsHarness

@MainActor
struct CoverPickerStateTests {
    @Test("An unsuccessful cover save does not dismiss the picker")
    func failedSave() async throws {
        let state = CoverPickerState(
            counting: nil,
            changeTasks: .uncounted
        )
        var dismissed = false
        state.save(
            { throw StubError.notImplemented },
            report: { failure, here in here(failure) },
            onSaved: { dismissed = true }
        )
        try await Wait.until { !state.isSaving }
        #expect(!state.isSaving)
        #expect(!dismissed)
        #expect(state.error != nil)
        state.save(
            {},
            report: { failure, here in here(failure) },
            onSaved: { dismissed = true }
        )
        try await Wait.until { !state.isSaving }
        #expect(dismissed)
        #expect(state.error == nil)
    }

    @Test("A save that fails after the picker closed reaches the app")
    func aFailureAfterThePickerClosedReachesTheApp() async throws {
        var state: CoverPickerState? = CoverPickerState(
            counting: nil,
            changeTasks: .uncounted
        )
        let (answered, answer) = AsyncThrowingStream<Never, any Error>
            .makeStream()
        let line = Recorded<String?>(nil)
        state?
            .save(
                { for try await _ in answered {} },
                report: { failure, _ in line.change { $0 = failure.line } },
                onSaved: {}
            )
        state = nil

        answer.finish(
            throwing: BridgeError.Diagnostic(
                category: .network,
                detail: "offline"
            )
        )
        try await Wait.until { line.value != nil }
        #expect(
            line.value?.hasPrefix("Could not change the cover: ") == true
        )
    }
}
