import AppKit
import Observation
import SwiftUI
import Testing

@testable import LibraryKit
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeWorkBudgets

/// The question before an album is deleted, over a window of its own.
@MainActor
@Suite("Asking before an album is deleted")
struct DeleteConfirmationTests {
    /// What the view under the question keeps.
    @MainActor
    @Observable
    final class Asked {
        var albumId: String? = "album-1"
        var deleted: [String] = []
    }

    private struct Subject: View {
        @Bindable
        var asked: Asked

        var body: some View {
            Color.clear.deleteAlbumConfirmation(albumId: $asked.albumId) {
                asked.deleted.append($0)
            }
        }
    }

    // The question is a sheet, which takes the key focus.
    @Test(
        "Cancel in the question before a delete deletes nothing",
        AppHost.foreground
    )
    func cancelDeletesNothing() async throws {
        let asked = Asked()
        try await HostedComponent.hosting(
            Subject(asked: asked),
            size: NSSize(width: 600, height: 400)
        ) { component in
            try await component.settle("the question to show") {
                component.window.attachedSheet != nil
            }
            let question = try #require(component.window.attachedSheet)

            try await component.interact(.libraryBrowse(.cancelAlbumDelete)) {
                try component.click("Cancel", in: question)
            }

            #expect(question.sheetParent == nil)
            #expect(asked.albumId == nil)
            #expect(asked.deleted.isEmpty)
        }
    }
}
