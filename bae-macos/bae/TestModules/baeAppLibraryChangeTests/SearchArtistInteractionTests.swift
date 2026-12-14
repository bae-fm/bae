import Testing

@testable import MacServices
@testable import bae
@testable import baeAppTestSupport

/// The person opens an artist the search found, in a window of the running app
/// over this bundle's library, where a guest's name finds one album and one
/// artist, both in view in the results card.
///
/// Spec, §2.1: a person the search found opens their page in place, with Back.
@MainActor
@Suite("Opening an artist the search found")
struct SearchArtistInteractionTests {
    @Test("A picked artist opens their page, with Back")
    func pickedArtistOpensTheirPage() async throws {
        try await GridWindow.open(.landscape) { run in
            let uiStore = run.target.uiStore
            try await run.search(for: "Guest One")
            let result = try await run.resultPoint("Guest One")

            let over = try await run.overBudget(
                .openSearchArtist,
                settling: "the page of Guest One to open",
                until: { !uiStore.libraryPages.isEmpty }
            ) {
                try run.click(at: result)
            }

            #expect(try run.lists("Guest One"))
            #expect(
                run.buttonNames().contains { $0.hasPrefix("Back to") },
                "the window has no Back: \(run.buttonNames())"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
