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
        var errors: [any Error] = []
        let task = write.select(.more) { _ in
            entered.change { $0 = true }
            await gate.pass()
            throw Refusal.database
        } report: {
            errors.append($0)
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
        await task.value
        #expect(write.selection == nil)
        #expect(errors.count == 1)
        #expect(errors.first as? Refusal == .database)
    }
}
