import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A field that rewrites what the person types loses the edit when its editor
/// refuses the rewritten text, which the app's error alert tells them.
@MainActor
struct RefusedRewriteTests {
    @Test
    func aCommittedFieldShowsARefusedRewrite() async throws {
        try await refuseARewrite(
            of: CommittedTextField(
                placeholder: "Port",
                value: "",
                kind: .plain(filter: { $0.filter(\.isNumber) }),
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
