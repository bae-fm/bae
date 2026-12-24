import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct CommittedTextFieldOffTests {
    /// A field turned off while typed into is left: it sends the typed text
    /// without waiting for the pause to end, keeps no draft, and shows the
    /// stored value from then on.
    @Test(arguments: [false, true])
    func turningOffSendsWhatWasTyped(secret: Bool) async throws {
        // Never advanced before the field is off, so the pause does not end.
        let clock = ManualClock()
        var sent: [String] = []
        func field(value: String, off: Bool) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                secret: secret,
                onCommit: {
                    sent.append($0)
                    return .stored
                }
            )
            .disabled(off)
            .environment(\.debounceClock, DebounceClock(clock))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "", off: false),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("typed", into: window, host)
            await clock.untilSleeps(begun: 1)
            #expect(sent.isEmpty)

            host.rootView.content = field(value: "", off: true)
            try await SnapshotTestSupport.untilWindows {
                editor.currentEditor() == nil && !sent.isEmpty
            }
            clock.advance(by: CommittedTextField.commitDelay)
            try await SnapshotTestSupport.settle(host)
            #expect(sent == ["typed"])

            // A field with a draft of its own would not take this value.
            host.rootView.content = field(value: "stored", off: false)
            try await SnapshotTestSupport.untilWindows {
                editor.stringValue == "stored"
            }
            #expect(sent == ["typed"])
        }
    }

    /// Save turns its form's fields off and asks them to finish, in either
    /// order: a field that turned off first is still sending its text then.
    @Test(arguments: [false, true])
    func aCommitRequestWaitsForATurnedOffField(secret: Bool) async throws {
        let commands = EditingCommitCommands()
        let (release, released) = AsyncStream.makeStream(of: Void.self)
        var sending: [String] = []
        var sent: [String] = []
        func field(off: Bool) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: "",
                secret: secret,
                editingCommands: commands,
                onCommit: { text in
                    sending.append(text)
                    for await _ in release { break }
                    sent.append(text)
                    return .stored
                }
            )
            .disabled(off)
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(off: false),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("typed", into: window, host)

            host.rootView.content = field(off: true)
            try await SnapshotTestSupport.untilWindows {
                editor.currentEditor() == nil && !sending.isEmpty
            }
            var sentAtReturn: [String]?
            let request = Task {
                _ = await commands.commitActiveEdits()
                sentAtReturn = sent
            }
            try await SnapshotTestSupport.settle(host)
            released.yield()
            await request.value
            #expect(sentAtReturn == ["typed"])
        }
    }

    /// Core refused what the field sent, and the person left the field: the
    /// field keeps the text, and the next request sends it again.
    @Test
    func aRefusedTextIsSentAgainByTheNextRequest() async throws {
        let commands = EditingCommitCommands()
        var sent: [String] = []
        var refuses = true
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                editingCommands: commands,
                onCommit: {
                    sent.append($0)
                    return refuses ? .notStored : .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "stored"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("typed", into: window, host)
            let typed = editor.stringValue
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)

            // A stored value that changes does not replace the refused text.
            host.rootView.content = field(value: "changed")
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == typed)

            refuses = false
            let answer = await commands.commitActiveEdits()

            #expect(answer == .stored)
            #expect(sent == [typed, typed])
        }
    }

    /// A command that is cancelled while it waits for the field, such as one
    /// whose view goes away, leaves the field's write running.
    @Test
    func aCancelledRequestLeavesTheWriteRunning() async throws {
        let commands = EditingCommitCommands()
        let (release, released) = AsyncStream.makeStream(of: Void.self)
        var sending = false
        var cancelled: Bool?
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Username",
                value: "",
                editingCommands: commands,
                onCommit: { _ in
                    sending = true
                    for await _ in release { break }
                    cancelled = Task.isCancelled
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock())),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            _ = try await type("typed", into: window, host)
            let request = Task { await commands.commitActiveEdits() }
            try await SnapshotTestSupport.untilWindows { sending }

            request.cancel()
            released.yield()

            #expect(await request.value == .stored)
            #expect(cancelled == false)
        }
    }

    /// A write that a later one replaces answers as the later one does, so
    /// a command that waits for it goes on with the text the person sees.
    @Test
    func aReplacedWriteAnswersAsTheOneThatReplacedIt() async throws {
        let commands = EditingCommitCommands()
        let (release, released) = AsyncStream.makeStream(of: Void.self)
        var sent: [String] = []
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Username",
                value: "",
                editingCommands: commands,
                onCommit: { text in
                    sent.append(text)
                    guard sent.count == 1 else { return .stored }
                    // The later write's cancel ends this wait.
                    for await _ in release { break }
                    return Task.isCancelled ? .notStored : .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock())),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("typed", into: window, host)
            let request = Task { await commands.commitActiveEdits() }
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)

            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)
            try HostedInput.type("typed again", in: window)
            try HostedInput.keyDown(.return, in: window)

            #expect(await request.value == .stored)
            #expect(sent.count == 2)
            released.finish()
        }
    }

    /// An undo and a redo change the text as typing does: the field sends
    /// what it then shows after the pause.
    @Test
    func anUndoIsSentAsTypingIs() async throws {
        let clock = ManualClock()
        var sent: [String] = []
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                onCommit: {
                    sent.append($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(clock))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "ab"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("", into: window, host)
            let delay = CommittedTextField.commitDelay
            /// Waits out the pause after the `count`th change, and shows the
            /// field what the store then has.
            @MainActor
            func pause(_ count: Int) async throws {
                await clock.untilSleeps(begun: count)
                clock.advance(by: delay)
                try await SnapshotTestSupport.untilWindows {
                    sent.count == count
                }
                host.rootView.content = field(value: sent[count - 1])
                try await SnapshotTestSupport.settle(host)
            }
            try HostedInput.keyDown(.rightArrow, in: window)
            try HostedInput.type("c", in: window)
            try await pause(1)
            try HostedInput.undo(in: window)
            #expect(editor.stringValue == "ab")
            try await pause(2)
            try HostedInput.redo(in: window)
            try await pause(3)

            #expect(sent == ["abc", "ab", "abc"])
        }
    }

    /// The password waits for Return, after an undo too.
    @Test
    func aSecretFieldSendsTheUndoneTextOnReturn() async throws {
        let clock = ManualClock()
        var sent: [String] = []
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Password",
                value: value,
                secret: true,
                savesOnlyWhenFinished: true,
                onCommit: {
                    sent.append($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(clock))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "ab"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("", into: window, host)
            try HostedInput.keyDown(.rightArrow, in: window)
            try HostedInput.type("c", in: window)
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            host.rootView.content = field(value: "abc")
            try await SnapshotTestSupport.settle(host)

            try HostedInput.undo(in: window)
            #expect(editor.stringValue == "ab")
            clock.advance(by: CommittedTextField.commitDelay)
            try await SnapshotTestSupport.settle(host)
            #expect(sent == ["abc"])

            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(sent == ["abc", "ab"])
        }
    }

    /// The characters a filter drops are no part of what an undo takes back.
    @Test
    func anUndoAfterADroppedCharacterTakesTheTypingBack() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Port",
                value: "",
                filter: { $0.filter(\.isNumber) },
                onCommit: { _ in .stored }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock())),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("1a2", into: window, host)
            #expect(editor.stringValue == "12")
            try HostedInput.undo(in: window)
            #expect(editor.stringValue == "")
            try HostedInput.redo(in: window)
            #expect(editor.stringValue == "12")
        }
    }

    /// The hosted field, focused, with `text` typed into it.
    private func type(
        _ text: String,
        into window: NSWindow,
        _ host: NSView
    ) async throws -> NSTextField {
        host.layoutSubtreeIfNeeded()
        let editor = try #require(
            host.firstDescendant(ofType: NSTextField.self)
        )
        HostedInput.focus(editor, in: window)
        try await SnapshotTestSupport.settle(host)
        try HostedInput.type(text, in: window)
        return editor
    }
}
