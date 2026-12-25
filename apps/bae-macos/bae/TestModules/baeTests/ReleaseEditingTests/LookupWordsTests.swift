import BaeKit
import Testing

@testable import ReleaseEditing

/// How a failed lookup reads: its reason on its own, and the line that names
/// the catalog.
struct LookupWordsTests {
    @Test("a failure line states the status where the provider gave one")
    func aFailureLineStatesTheStatusWhereOneWasSeen() {
        let seen = BridgeLookupFailure.provider(status: 503)
        #expect(
            seen.badgeLine == "The metadata provider returned an error (503)"
        )
        #expect(
            seen.unreadDocumentLine
                == "Failed to load release details: The metadata provider returned an error (503)"
        )
        #expect(
            BridgeLookupFailure.provider(status: nil).badgeLine
                == "The metadata provider returned an error"
        )
    }

    @Test("a catalog's line names the catalog")
    func aCatalogLineNamesTheCatalog() {
        let failure = BridgeCatalogFailure(source: .discogs, failure: .timeout)
        #expect(failure.line == "Discogs did not answer in time.")
    }
}
