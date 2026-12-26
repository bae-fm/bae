import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The app's error alert tells the person when a field loses their edit, as a
/// field that rewrites what they type does when its editor refuses the
/// rewritten text.
@MainActor
struct RefusedRewriteTests {
    @Test
    func aCommittedFieldShowsARefusedRewrite() async throws {
        try await refuseARewrite(
            of: CommittedTextField(
                placeholder: "Port",
                value: "",
                kind: .digits(upTo: 5),
                onCommit: { _ in .stored }
            )
        )
    }

    @Test
    func aPinFieldShowsARefusedRewrite() async throws {
        try await refuseARewrite(
            of: MacPinField(digits: 4, value: .constant(""))
        )
    }

    /// A PIN field takes edits from its own text field alone, so an edit that
    /// another object sends is a bug, and the field drops that edit.
    @Test
    func aPinFieldShowsAnEditFromAnotherObject() async throws {
        let uiStore = UiStore()
        try await SnapshotTestSupport.withHostedWindow(
            MacPinField(digits: 4, value: .constant(""))
                .environment(uiStore)
                .environment(BugReports.recording()),
            size: NSSize(width: 280, height: 80)
        ) { _, host in
            host.layoutSubtreeIfNeeded()
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )

            field.delegate?.controlTextDidChange?(
                Notification(name: NSControl.textDidChangeNotification)
            )

            #expect(uiStore.lastError?.isBug == true)
        }
    }

    /// `view`'s field, which keeps only digits, asked about a letter and a
    /// digit by an editor that refuses the digit alone.
    private func refuseARewrite(of view: some View) async throws {
        let uiStore = UiStore()
        try await SnapshotTestSupport.withHostedWindow(
            view
                .environment(uiStore)
                .environment(BugReports.recording()),
            size: NSSize(width: 280, height: 80)
        ) { window, host in
            host.layoutSubtreeIfNeeded()
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(field, in: window)
            try await SnapshotTestSupport.settle(host)

            try HostedInput.askRefusingEditor(of: field, toInsert: "a1")

            #expect(uiStore.lastError?.isBug == true)
            #expect(field.stringValue == "")
        }
    }
}
