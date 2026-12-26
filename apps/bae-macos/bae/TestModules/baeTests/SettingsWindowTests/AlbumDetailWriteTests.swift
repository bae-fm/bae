import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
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
        let reporter = RecordingBugReporter()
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
        write.select(
            .more,
            library: library,
            bugReporter: BugReports(reporter),
            report: report
        )
        do {
            try await Wait.until { entered.value }
        }
        catch {
            await gate.open()
            throw error
        }
        write.select(
            .less,
            library: library,
            bugReporter: BugReports(reporter),
            report: report
        )
        #expect(write.selection == .less)
        await gate.open()
        try await Wait.until {
            write.selection == nil && !errors.value.isEmpty
        }
        #expect(errors.value == [.database])
    }

    @Test("A write that ends as cancelled is a reported bug the person sees")
    func cancelledWriteIsABug() async throws {
        let write = AlbumDetailWrite()
        let reporter = RecordingBugReporter()
        let lines = Recorded<[String?]>([])
        let library = Library(
            setAlbumHeadDetail: { _ in throw CancellationError() }
        )
        write.select(.more, library: library, bugReporter: BugReports(reporter))
        {
            let line = DisplayError($0)?.line
            lines.change { $0.append(line) }
        }
        try await Wait.until { write.selection == nil }
        #expect(reporter.operations == ["Save the Detail choice"])
        #expect(lines.value == ["Something went wrong."])
    }

    @Test("a choice counts from the press, with the choices before it")
    func countsFromThePress() async throws {
        let line = OwedAnswers()
        let method = "setAlbumHeadDetail"
        line.hold(call: method)
        let write = AlbumDetailWrite()
        let reporter = RecordingBugReporter()
        let library = Library(
            setAlbumHeadDetail: { _ in try await line.call(method) {} },
            unanswered: line.unanswered
        )
        let report: (any Error) -> Void = {
            Issue.record("the write reported \($0)")
        }
        write.select(
            .more,
            library: library,
            bugReporter: BugReports(reporter),
            report: report
        )
        #expect(line.unanswered.commandsRunning == 1)
        try await Wait.until { line.calls.all.count == 1 }

        // The second choice waits for the answer that the first waits for.
        write.select(
            .less,
            library: library,
            bugReporter: BugReports(reporter),
            report: report
        )
        #expect(line.unanswered.commandsRunning == 0)

        #expect(line.handOnHeld(call: method))
        #expect(line.unanswered.commandsRunning == 1)
        try await Wait.until { line.unanswered.commandsRunning == 0 }
        #expect(line.calls.all.count == 2)

        #expect(line.handOnHeld(call: method))
        try await Wait.until { line.unanswered.commandsRunning == 0 }
        #expect(write.selection == nil)
    }
}
