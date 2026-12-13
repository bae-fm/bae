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
        "A refused Detail write clears the selection and reports the error",
        arguments: [false, true]
    )
    func refusalReportsError(cancels: Bool) async throws {
        let write = AlbumDetailWrite()
        let entered = Recorded(false)
        let gate = FetchGate()
        let errors = Recorded<[Refusal?]>([])
        let library = Library(
            setAlbumHeadDetail: { _ in
                entered.change { $0 = true }
                await gate.pass()
                try Task.checkCancellation()
                throw Refusal.database
            }
        )
        write.select(.more, library: library) {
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

    @Test("A new Appearance pane waits for the old pane's submitted write")
    func nextPaneWritesAfterTheOldPane() async throws {
        let started = Recorded(false)
        let finished = Recorded<[BridgeAlbumHeadDetail]>([])
        let gate = FetchGate()
        let library = Library(
            setAlbumHeadDetail: { detail in
                if detail == .more {
                    started.change { $0 = true }
                    await gate.pass()
                }
                finished.change { $0.append(detail) }
            }
        )
        let first = AlbumDetailWrite()
        first.select(.more, library: library) { Issue.record($0) }
        do {
            try await Wait.until { started.value }
        }
        catch {
            await gate.open()
            throw error
        }
        first.cancel()

        let next = AlbumDetailWrite()
        next.select(.less, library: library) { Issue.record($0) }
        await gate.open()
        try await Wait.until { next.selection == nil }
        #expect(finished.value == [.more, .less])
    }
}
