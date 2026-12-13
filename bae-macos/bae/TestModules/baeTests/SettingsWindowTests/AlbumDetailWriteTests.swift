import BaeKit
import BaeKitStore
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
struct AlbumDetailWriteTests {
    private enum Refusal: Error, Equatable { case database }

    @Test(
        "A refused Detail write clears the selection and reports the error",
        arguments: [false, true]
    )
    func refusalReportsError(cancels: Bool) async throws {
        let write = AlbumDetailWrite()
        let entered = Recorded(false)
        let gate = FetchGate()
        let errors = Recorded<[Refusal?]>([])
        write.select(.more) { _ in
            entered.change { $0 = true }
            await gate.pass()
            try Task.checkCancellation()
            throw Refusal.database
        } report: {
            let refusal = $0 as? Refusal
            errors.change { $0.append(refusal) }
        }
        #expect(write.selection == .more)
        do {
            try await Wait.until { entered.value }
        }
        catch {
            await gate.open()
            throw error
        }
        if cancels {
            write.cancel()
            #expect(write.selection == nil)
        }
        await gate.open()
        try await Wait.until {
            write.selection == nil && !errors.value.isEmpty
        }
        #expect(errors.value == [.database])
    }
}
