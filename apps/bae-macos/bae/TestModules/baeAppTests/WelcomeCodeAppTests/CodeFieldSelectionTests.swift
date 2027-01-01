import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import WelcomeScreen
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
@Suite("The code field's selection")
struct CodeFieldSelectionTests {
    @Test("the code field selects its text and points in the chosen accent")
    func theCodeFieldSelectsInTheChosenAccent() async throws {
        let size = NSSize(width: 400, height: 100)
        let accent = AccentChoice.mint
        let form = LibrarySetup.stub()
            .bootstrapForm(entry: .code, onLibraryReady: { _, _ in })
        try await SnapshotTestSupport.withHostedWindow(
            CodeField(form: form)
                .environment(BugReports.recording())
                .frame(width: size.width, height: size.height)
                .appearance(mode: .dark, accent: accent, tone: .midnight),
            size: size
        ) { window, host in
            window.appearance = NSAppearance(named: .darkAqua)
            try await Wait.untilLaidOut(host) {
                window.firstResponder is NSTextView
            }
            let editor = try #require(window.firstResponder as? NSTextView)
            try SnapshotTestSupport.expectColours(
                of: editor,
                in: window,
                are: accent
            )
        }
    }
}
