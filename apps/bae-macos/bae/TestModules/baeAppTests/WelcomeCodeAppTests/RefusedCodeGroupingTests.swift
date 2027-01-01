import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import WelcomeScreen
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The code field groups what the person types. When its editor refuses the
/// grouped text, the edit is lost, which the form tells them.
@MainActor
struct RefusedCodeGroupingTests {
    @Test
    func theFormShowsARefusedGrouping() async throws {
        let form = LibrarySetup.stub()
            .bootstrapForm(entry: .code, onLibraryReady: { _, _ in })
        try await SnapshotTestSupport.withHostedWindow(
            CodeField(form: form)
                .environment(BugReports.recording()),
            size: NSSize(width: 400, height: 100)
        ) { window, host in
            host.layoutSubtreeIfNeeded()
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(field, in: window)
            try await SnapshotTestSupport.settle(host)

            try HostedInput.askRefusingEditor(of: field, toInsert: "abcdefgh")

            #expect(form.error?.isBug == true)
            #expect(form.codeInput == "")
        }
    }
}
