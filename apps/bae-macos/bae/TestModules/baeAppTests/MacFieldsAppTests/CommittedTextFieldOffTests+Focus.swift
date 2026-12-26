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
    /// A request to finish the edits sends the typed text, and leaving the
    /// field sends nothing more.
    @Test
    func aCommitRequestSendsAPendingEditOnceBeforeBlur() async throws {
        let commands = EditingCommitCommands()
        // Never advanced before the request, so the pause does not end.
        let clock = ManualClock()
        var sent: [String] = []
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Username",
                value: "",
                editingCommands: commands,
                onCommit: {
                    sent.append($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(clock)),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("typed", into: window, host)
            let typed = editor.stringValue
            try await clock.untilSleeps(begun: 1)

            #expect(await commands.commitActiveEdits() == .stored)
            #expect(sent == [typed])

            HostedInput.focus(nil, in: window)
            clock.advance(by: CommittedTextField.commitDelay)
            try await SnapshotTestSupport.settle(host)
            #expect(sent == [typed])
        }
    }

    /// Core refuses the text that Return sends before the pause would end.
    @Test
    func thePauseSendsNothingAfterReturn() async throws {
        let clock = ManualClock()
        var sent: [String] = []
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Username",
                value: "",
                onCommit: {
                    sent.append($0)
                    return .notStored
                }
            )
            .environment(\.debounceClock, DebounceClock(clock)),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("typed", into: window, host)
            let typed = editor.stringValue
            try await clock.untilSleeps(begun: 1)
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)

            clock.advance(by: CommittedTextField.commitDelay)
            try await SnapshotTestSupport.settle(host)
            #expect(sent == [typed])
        }
    }

    @Test
    func focusedFieldRingsOutsideItsOwnOutline() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Username",
                value: "",
                onCommit: { _ in .stored }
            )
            .frame(width: 200)
            .padding(20),
            size: NSSize(width: 240, height: 80)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            // The editor's alignment rectangle is the field's outline.
            let outline = editor.convert(
                editor.alignmentRect(forFrame: editor.bounds),
                to: host
            )
            /// How opaque the window is `distance` left of the outline.
            @MainActor
            func ink(leftBy distance: CGFloat) throws -> CGFloat {
                let bitmap = try SnapshotTestSupport.bitmap(of: host)
                let scale = CGFloat(bitmap.pixelsWide) / host.bounds.width
                let colour = bitmap.colorAt(
                    x: Int((outline.minX - distance) * scale),
                    y: Int(outline.midY * scale)
                )
                return try #require(colour).alphaComponent
            }
            #expect(try ink(leftBy: 2.5) == 0)

            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(try ink(leftBy: 0.5) > 0)
            #expect(try ink(leftBy: 2.5) > 0)
            #expect(try ink(leftBy: 3.5) == 0)
        }
    }

    @Test
    func storedUpdateWaitsForTheEditorToLoseFocus() async throws {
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
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "Home music"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)

            host.rootView.content = field(value: "Library name")
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == "Home music")

            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == "Library name")
            #expect(sent.isEmpty)
        }
    }

    /// The field shows the text that core stored once it is left, and sends a
    /// change back to the old value.
    @Test
    func theOldValueTypedAfterAStoredTextIsSent() async throws {
        var sent: [String] = []
        var deliver: (String) -> Void = { _ in }
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                onCommit: {
                    sent.append($0)
                    deliver($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "old"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            deliver = { host.rootView.content = field(value: $0) }
            let editor = try await type("typed", into: window, host)
            let typed = editor.stringValue
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)

            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == typed)

            _ = try await type("old", into: window, host)
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(sent == [typed, "old"])
            // Lets go of the window, which the field's closure would keep.
            deliver = { _ in }
        }
    }

    @Test
    func laterValuesShowAfterTheReadOfTypedText() async throws {
        var sent: [String] = []
        var deliver: (String) -> Void = { _ in }
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                onCommit: {
                    sent.append($0)
                    deliver($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "old"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            deliver = { host.rootView.content = field(value: $0) }
            let editor = try await type("typed", into: window, host)
            let typed = editor.stringValue
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.settle(host)

            #expect(editor.stringValue == typed)
            for value in ["old", "later"] {
                host.rootView.content = field(value: value)
                try await SnapshotTestSupport.settle(host)
                #expect(editor.stringValue == value)
            }
            // Lets go of the window, which the field's closure would keep.
            deliver = { _ in }
        }
    }

    /// Core answers for the sent text once the field has lost the focus, and
    /// before the blur sends what was typed after it.
    @Test
    func textTypedOverASentOneIsSentWhenTheAnswerComesAsTheFieldIsLeft()
        async throws
    {
        var sent: [String] = []
        var leave = {}
        var deliver: (String) -> Void = { _ in }
        let (release, released) = AsyncStream.makeStream(of: Void.self)
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                onCommit: {
                    sent.append($0)
                    if sent.count == 1 {
                        for await _ in release { break }
                        leave()
                    }
                    deliver($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "old"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            deliver = { host.rootView.content = field(value: $0) }
            let editor = try await type("typed", into: window, host)
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)

            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)
            try HostedInput.type("typed again", in: window)
            try await SnapshotTestSupport.settle(host)
            let typedAgain = editor.stringValue

            leave = { HostedInput.focus(nil, in: window) }
            released.finish()
            try await SnapshotTestSupport.untilWindows { sent.count == 2 }
            try await SnapshotTestSupport.settle(host)
            #expect(sent.last == typedAgain)
            #expect(editor.stringValue == typedAgain)
            // Lets go of the window, which the field's closures would keep.
            leave = {}
            deliver = { _ in }
        }
    }

    /// The read of the sent text arrives during the next edit, and core's
    /// answer once the field has lost the focus, before the blur sends what was
    /// typed after it.
    @Test
    func textTypedOverASentOneIsSentWhenItsReadCameBeforeTheAnswer()
        async throws
    {
        var sent: [String] = []
        var leave = {}
        var deliver: (String) -> Void = { _ in }
        let (release, released) = AsyncStream.makeStream(of: Void.self)
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                onCommit: {
                    sent.append($0)
                    // The read of the first text arrives by itself, below.
                    guard sent.count == 1 else {
                        deliver($0)
                        return .stored
                    }
                    for await _ in release { break }
                    leave()
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "old"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            deliver = { host.rootView.content = field(value: $0) }
            let editor = try await type("typed", into: window, host)
            let typed = editor.stringValue
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)

            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)
            try HostedInput.type("typed again", in: window)
            try await SnapshotTestSupport.settle(host)
            let typedAgain = editor.stringValue
            host.rootView.content = field(value: typed)
            try await SnapshotTestSupport.settle(host)

            leave = { HostedInput.focus(nil, in: window) }
            released.finish()
            try await SnapshotTestSupport.untilWindows { sent.count == 2 }
            try await SnapshotTestSupport.settle(host)
            #expect(sent.last == typedAgain)
            #expect(editor.stringValue == typedAgain)
            // Lets go of the window, which the field's closures would keep.
            leave = {}
            deliver = { _ in }
        }
    }

    /// Two values arrive while core has not answered, one without the focus
    /// and one with it.
    @Test
    func theNewestValueShowsWhenTheAnswerComesAfterTheFieldIsLeft()
        async throws
    {
        var sent: [String] = []
        var answered = false
        let (release, released) = AsyncStream.makeStream(of: Void.self)
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                onCommit: {
                    sent.append($0)
                    for await _ in release { break }
                    answered = true
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "old"),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            let editor = try await type("typed", into: window, host)
            let typed = editor.stringValue
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.settle(host)

            host.rootView.content = field(value: "first")
            try await SnapshotTestSupport.settle(host)
            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)
            host.rootView.content = field(value: "second")
            try await SnapshotTestSupport.settle(host)
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.settle(host)

            released.finish()
            try await SnapshotTestSupport.untilWindows { answered }
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == "second")
            #expect(sent == [typed])
        }
    }

    @Test
    func anUntouchedFieldSendsNothing() async throws {
        var sent: [String] = []
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Album title",
                value: "Album Title",
                onCommit: {
                    sent.append($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock())),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(sent.isEmpty)

            _ = try await type("typed", into: window, host)
            let typed = editor.stringValue
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)
            #expect(sent == [typed])
        }
    }

    @Test
    func clearingAFieldIsAnEdit() async throws {
        var sent: [String] = []
        try await SnapshotTestSupport.withHostedWindow(
            CommittedTextField(
                placeholder: "Catalog number",
                value: "CAT-1",
                onCommit: {
                    sent.append($0)
                    return .stored
                }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock())),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)
            try HostedInput.keyDown(.delete, in: window)
            HostedInput.focus(nil, in: window)
            try await SnapshotTestSupport.untilWindows { !sent.isEmpty }
            try await SnapshotTestSupport.settle(host)
            #expect(sent == [""])
        }
    }

    @Test
    func anUnfocusedFieldShowsEachNewValue() async throws {
        func field(value: String) -> some View {
            CommittedTextField(
                placeholder: "Username",
                value: value,
                onCommit: { _ in .stored }
            )
            .environment(\.debounceClock, DebounceClock(ManualClock()))
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(value: "first"),
            size: NSSize(width: 280, height: 32)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            for value in ["second", "third"] {
                host.rootView.content = field(value: value)
                try await SnapshotTestSupport.settle(host)
                #expect(editor.stringValue == value)
            }
        }
    }
}
