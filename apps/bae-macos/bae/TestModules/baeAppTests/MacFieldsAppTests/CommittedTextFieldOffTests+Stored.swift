import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import baeAppTestSupport
@testable import baeTestSupport

/// When a field draws the stored value again, after a request to finish the
/// edits or after its own write.
extension CommittedTextFieldOffTests {
    @Test
    func aStoredUpdateShowsAfterACommitRequestWithNoTextTyped() async throws {
        let commands = EditingCommitCommands()
        var sent: [String] = []
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Library name",
                value: value,
                editingCommands: commands,
                onCommit: {
                    sent.append($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "Home music"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await focusedEditor(of: host, in: window)

            host.rootView.content = field(value: "Library name")
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == "Home music")

            _ = await commands.commitActiveEdits()
            try await SnapshotTestSupport.settle(host)

            #expect(editor.stringValue == "Library name")
            #expect(sent.isEmpty)
        }
    }

    @Test
    func aStoredUpdateShowsAfterACommitRequestOnceTheSentTextIsAnswered()
        async throws
    {
        let commands = EditingCommitCommands()
        let (release, released) = AsyncStream.makeStream(of: Void.self)
        var sent: [String] = []
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Library name",
                value: value,
                editingCommands: commands,
                onCommit: {
                    sent.append($0)
                    for await _ in release { break }
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "Home music"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await focusedEditor(of: host, in: window)
            try HostedInput.selectAll(in: window)
            try HostedInput.type("typed", in: window)
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }

            host.rootView.content = field(value: "Library name")
            try await SnapshotTestSupport.settle(host)
            let request = Task { await commands.commitActiveEdits() }
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == "typed")

            released.yield()
            #expect(await request.value == .stored)
            try await SnapshotTestSupport.settle(host)

            #expect(editor.stringValue == "Library name")
            #expect(sent == ["typed"])
        }
    }

    /// Another write can set the old value back before the screen's read runs
    /// again, so the read delivers no new value, and the write of the field
    /// answers that core stored its text.
    @Test
    func aStoredTextThatAnotherWriteReplacedShowsTheStoredValue() async throws {
        let (release, released) = AsyncStream.makeStream(of: Void.self)
        var sent: [String] = []
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Library name",
                value: "Home music",
                onCommit: {
                    sent.append($0)
                    for await _ in release { break }
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock())),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await focusedEditor(of: host, in: window)
            try HostedInput.selectAll(in: window)
            try HostedInput.type("typed", in: window)
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == "typed")

            released.yield()
            try await SnapshotTestSupport.untilWindows {
                editor.stringValue == "Home music"
            }

            #expect(sent == ["typed"])
        }
    }

    /// The hosted field, focused, with nothing typed into it.
    private func focusedEditor(
        of host: NSView,
        in window: NSWindow
    ) async throws -> NSTextField {
        host.layoutSubtreeIfNeeded()
        let editor = try #require(
            host.firstDescendant(ofType: NSTextField.self)
        )
        HostedInput.focus(editor, in: window)
        try await SnapshotTestSupport.settle(host)
        return editor
    }
}
