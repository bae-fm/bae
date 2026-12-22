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
                onCommit: { sent.append($0) }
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
                await commands.commitActiveEdits()
                sentAtReturn = sent
            }
            try await SnapshotTestSupport.settle(host)
            released.yield()
            await request.value
            #expect(sentAtReturn == ["typed"])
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
