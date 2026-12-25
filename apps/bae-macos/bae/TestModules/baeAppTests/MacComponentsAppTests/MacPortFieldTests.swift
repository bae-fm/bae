import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The port field takes five ASCII digits and draws them each as wide as the
/// others, as the boards draw a port, whether it saves the port itself or
/// edits its caller's text.
@MainActor
@Suite("Port field")
struct MacPortFieldTests {
    enum Commit: CaseIterable {
        case stored, draft
    }

    @Test(
        "its digits are each as wide as the others",
        arguments: Commit.allCases
    )
    func digitsAreTabular(commit: Commit) async throws {
        let size = NSSize(width: 200, height: 80)
        try await SnapshotTestSupport.withHostedWindow(
            field(commit, port: .constant("47777"))
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .filter(\.isEditable)
            let editor = try #require(fields.first)
            let font = try #require(editor.font)
            #expect(width("11111", in: font) == width("44444", in: font))
        }
    }

    @Test(
        "a paste into it keeps five ASCII digits and a full port takes no more",
        arguments: Commit.allCases
    )
    func portFiltersPasteToFiveAsciiDigits(commit: Commit) async throws {
        let typed = TypedPort()
        let size = NSSize(width: 200, height: 80)
        try await SnapshotTestSupport.withHostedWindow(
            field(commit, port: Bindable(typed).port)
                .environment(BugReports.recording()),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(field, in: window)
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(field.currentEditor() as? NSTextView)

            try HostedInput.paste("０0:12a-34567", into: editor)
            try await SnapshotTestSupport.settle(host)

            #expect(editor.string == "01234")
            if commit == .draft {
                #expect(typed.port == "01234")
            }

            editor.setSelectedRange(NSRange(location: 1, length: 0))
            try HostedInput.paste("9", into: editor)
            try await SnapshotTestSupport.settle(host)
            #expect(editor.string == "01234")
        }
    }

    /// The field as it saves `port`'s first value itself, or over `port` as
    /// its caller's text.
    @ViewBuilder
    private func field(_ commit: Commit, port: Binding<String>) -> some View {
        switch commit {
        case .stored:
            MacPortField(value: port.wrappedValue, onCommit: { _ in .stored })
        case .draft:
            MacPortField(draft: port)
        }
    }

    private func width(_ digits: String, in font: NSFont) -> CGFloat {
        (digits as NSString).size(withAttributes: [.font: font]).width
    }
}

/// The text a port field's caller keeps.
@MainActor
@Observable
private final class TypedPort {
    var port = ""
}
