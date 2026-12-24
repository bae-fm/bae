import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

extension CommittedTextFieldOffTests {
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
                kind: .secret,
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
                kind: .plain(filter: { $0.filter(\.isNumber) }),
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
}
