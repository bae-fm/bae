import SwiftUI
import Testing

@testable import BaeKitViews
@testable import baeAppHost
@testable import baePlaybackTestSupport
@testable import baeWorkBudgets

/// Where the condition that ends a counted interaction is read.
@MainActor
@Suite("Counted waits", .serialized)
struct CountedWaitTests {
    @Test("The work of an until condition counts for no view")
    func aConditionReadsOutsideTheCount() async throws {
        try await PlaybackInteractionWindow.openPlaylistPage { run, _ in
            let instance = Namespace().wrappedValue
            // The condition's two body runs stand for the work that a read of
            // the accessibility tree starts, whose amount varies by run.
            let over = try await run.overBudget(
                .queueAndPlaylists(.openListedTrackMenu),
                settling: "the condition to hold",
                until: {
                    for _ in 1...2 {
                        run.viewWork.countBody(
                            of: "CountedWaitTests",
                            instance: instance
                        )
                    }
                    return true
                },
                {}
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
