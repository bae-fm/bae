import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct PinFieldPasteTests {
    @Test(
        "a paste over two digits of a PIN takes the digits that fit between the others"
    )
    func digitReplacementPreservesTheSuffixAndLeadingZero() async throws {
        let typed = TypedPin()
        try await SnapshotTestSupport.withHostedWindow(
            MacPinField(digits: 4, value: Bindable(typed).pin)
                .environment(BugReports.recording()),
            size: NSSize(width: 300, height: 60)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(field, in: window)
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(field.currentEditor() as? NSTextView)
            let middle = NSRange(location: 1, length: 2)

            editor.setSelectedRange(middle)
            try HostedInput.paste("４9z87", into: editor)
            try await SnapshotTestSupport.settle(host)
            #expect(editor.string == "0983")
            #expect(typed.pin == "0983")

            // A paste with no ASCII digit leaves the selection as it was.
            editor.setSelectedRange(middle)
            try HostedInput.paste("４x", into: editor)
            try await SnapshotTestSupport.settle(host)
            #expect(editor.string == "0983")
            #expect(editor.selectedRange() == middle)
            #expect(typed.pin == "0983")
        }
    }
}

/// The PIN the field's caller keeps.
@MainActor
@Observable
private final class TypedPin {
    var pin = "0123"
}
