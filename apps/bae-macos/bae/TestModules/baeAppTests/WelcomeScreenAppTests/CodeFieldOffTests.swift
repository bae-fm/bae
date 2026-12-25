import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import WelcomeScreen
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct CodeFieldOffTests {
    /// The restore's screen turns its field off while a restore runs.
    @Test("a code field turned off draws no ring and takes the keyboard back")
    func theRingFollowsTheKeyboard() async throws {
        let form = LibrarySetup.stub()
            .bootstrapForm(entry: .code, onLibraryReady: { _, _ in })
        try await SnapshotTestSupport.expectNoRingWhileOff(
            CodeField(form: form),
            size: NSSize(width: 400, height: 100)
        )
    }
}
