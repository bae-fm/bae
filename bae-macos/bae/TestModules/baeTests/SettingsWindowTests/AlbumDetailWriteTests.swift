import BaeKit
import BaeKitServices
import BaeKitStore
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
struct AlbumDetailWriteTests {
    private enum Refusal: Error, Equatable { case database }

    @Test(
        "A refused Detail write that a newer choice replaced reports its error"
    )
    func replacedRefusalReportsError() async throws {
        let write = AlbumDetailWrite()
        let entered = Recorded(false)
        let gate = FetchGate()
        let errors = Recorded<[Refusal?]>([])
        let library = Library(
            setAlbumHeadDetail: { detail in
                guard detail == .more else { return }
                entered.change { $0 = true }
                await gate.pass()
                try Task.checkCancellation()
                throw Refusal.database
            }
        )
        let report: (any Error) -> Void = {
            let refusal = $0 as? Refusal
            errors.change { $0.append(refusal) }
        }
        write.select(.more, library: library, report: report)
        do {
            try await Wait.until { entered.value }
        }
        catch {
            await gate.open()
            throw error
        }
        write.select(.less, library: library, report: report)
        #expect(write.selection == .less)
        await gate.open()
        try await Wait.until {
            write.selection == nil && !errors.value.isEmpty
        }
        #expect(errors.value == [.database])
    }
}
