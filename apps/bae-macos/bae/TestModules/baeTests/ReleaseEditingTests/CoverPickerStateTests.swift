import BaeKit
import BaeKitServices
import Testing

@testable import ImportConfirmation
@testable import ShotsHarness

@MainActor
struct CoverPickerStateTests {
    @Test("An unsuccessful cover save does not dismiss the picker")
    func failedSave() async throws {
        let state = CoverPickerState(counting: nil)
        var dismissed = false
        state.save(
            { throw StubError.notImplemented },
            onSaved: { dismissed = true }
        )
        try await Wait.until { !state.isSaving }
        #expect(!state.isSaving)
        #expect(!dismissed)
        #expect(state.error != nil)
        state.save(
            {},
            onSaved: { dismissed = true }
        )
        try await Wait.until { !state.isSaving }
        #expect(dismissed)
        #expect(state.error == nil)
    }
}
