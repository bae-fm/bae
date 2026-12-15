import Testing

@testable import MacServices
@testable import bae
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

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
        try await GridWindow.openPage(
            searching: "Guest One",
            result: "Guest One",
            as: .openSearchArtist
        )
    }
}
