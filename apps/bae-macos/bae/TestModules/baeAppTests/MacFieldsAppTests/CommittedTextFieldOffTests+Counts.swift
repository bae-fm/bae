import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// When a command that waits for a field's write counts. A test's wait finds
/// the app settled when no command counts and no call waits in the fake, so
/// neither may happen while such a command has its next step to do.
extension CommittedTextFieldOffTests {
    /// The two ways a command waits for the writes of the fields.
    enum FieldWait: CaseIterable {
        /// As Import does: it sends the writes, and waits for them later.
        case sent
        /// As the release editor's Save does.
        case committed

        @MainActor
        func run(_ commands: EditingCommitCommands) async {
            switch self {
            case .sent:
                let edits = commands.sendActiveEdits()
                _ = await EditingCommitCommands.answer(of: edits)
            case .committed:
                _ = await commands.commitActiveEdits()
            }
        }
    }

    @Test(arguments: FieldWait.allCases)
    func aCommandCountsExceptWhileItsOwnWriteWaits(
        wait: FieldWait
    ) async throws {
        try await withCountedField { field in
            try await field.type("typed", in: self)
            let command = field.command(wait)
            field.recordIdles()

            try await field.untilCalls(1)
            #expect(field.counted == 0)
            #expect(field.line.handOnNext())
            #expect(field.counted == 1)
            await command.value

            #expect(field.steps.all.count == 1)
            #expect(field.idles.all.isEmpty)
            try await Wait.until { field.counted == 0 }
        }
    }

    /// The field sent its write before the command, as when it lost the focus.
    @Test(arguments: FieldWait.allCases)
    func aCommandCountsFromTheAnswerToAnEarlierWrite(
        wait: FieldWait
    ) async throws {
        try await withCountedField { field in
            try await field.type("typed", in: self)
            HostedInput.focus(nil, in: field.window)
            try await field.untilCalls(1)
            #expect(field.counted == 0)

            let command = field.command(wait)
            field.recordIdles()
            // The command has started to wait.
            try await Wait.until { field.counted == 0 }
            #expect(field.line.handOnNext())
            await command.value

            #expect(field.steps.all.count == 1)
            #expect(field.idles.all.isEmpty)
        }
    }

    /// The person types on while the command waits, and the later write
    /// replaces the one the command waits for, which the field sent before the
    /// command or the command itself sent.
    @Test(arguments: [false, true])
    func aCommandWaitsForTheWriteThatReplacedItsWrite(
        sentBefore: Bool
    ) async throws {
        try await withCountedField { field in
            let editor = try await field.type("typed", in: self)
            if sentBefore {
                HostedInput.focus(nil, in: field.window)
                try await field.untilCalls(1)
            }
            let command = field.command(.sent)
            field.recordIdles()
            try await field.untilCalls(1)
            try await Wait.until { field.counted == 0 }

            HostedInput.focus(editor, in: field.window)
            try await SnapshotTestSupport.settle(field.host)
            try HostedInput.type("typed again", in: field.window)
            try HostedInput.keyDown(.return, in: field.window)
            try await field.untilCalls(2)

            // The first write's answer leaves the command waiting.
            #expect(field.line.handOnNext())
            try await Wait.until {
                field.line.onTheirWay == 0 && field.counted == 0
            }
            #expect(field.steps.all.isEmpty)
            #expect(field.line.handOnNext())
            await command.value

            #expect(field.steps.all.count == 1)
            #expect(field.idles.all.isEmpty)
        }
    }

    /// A hosted field whose write is a call that waits in a fake core, and what
    /// a test reads of it and of the command that waits for it.
    @MainActor
    private struct CountedField {
        let window: NSWindow
        let host: NSView
        let line: OwedAnswers
        let commands: EditingCommitCommands
        /// The step each command does once its wait ends.
        let steps = CallLog<String>()
        /// The changes of the count that left nothing to wait for while a
        /// command had its step to do.
        let idles = CallLog<Int>()

        var counted: Int { line.unanswered.commandsRunning }

        @discardableResult
        func type(
            _ text: String,
            in tests: CommittedTextFieldOffTests
        ) async throws -> NSTextField {
            try await tests.type(text, into: window, host)
        }

        func command(_ wait: FieldWait) -> Task<Void, Never> {
            UnansweredCommand.task(counting: line.unanswered) {
                [commands, steps] in
                await wait.run(commands)
                steps.record("the next step")
            }
        }

        func recordIdles() {
            line.unanswered.afterEachChangeOfCommands {
                [line, steps, idles] in
                let commands = line.unanswered.commandsRunning
                if steps.all.isEmpty, commands == 0, line.waitingCalls.isEmpty {
                    idles.record(commands)
                }
            }
        }

        func untilCalls(_ count: Int) async throws {
            try await Wait.until { line.owed == count }
        }
    }

    private func withCountedField(
        _ test: (CountedField) async throws -> Void
    ) async throws {
        let line = OwedAnswers()
        let commands = EditingCommitCommands()
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Username",
                value: "",
                editingCommands: commands,
                onCommit: { text in
                    do {
                        try await line.call("save", text) {}
                        return .stored
                    }
                    catch {
                        return .notStored
                    }
                }
            )
            .environment(\.commandCount, line.unanswered)
            .environment(\.debounceClock, DebounceClock(ManualClock())),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            try await test(
                CountedField(
                    window: window,
                    host: host,
                    line: line,
                    commands: commands
                )
            )
        }
    }
}
