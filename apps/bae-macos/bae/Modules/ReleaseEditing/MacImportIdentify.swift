import BaeKit
import BaeKitStore
import MacServices
import SwiftUI

enum MacImportIdentify {
    // MARK: - Search dispatch

    /// Submit the form's query: every configured provider is asked at once and
    /// each answer lands on the candidate's runtime, which the pane draws — so
    /// nothing here waits for a result or holds one. Core clears the failure
    /// the pane states as the search starts. The importer counts the call
    /// among its unanswered commands from the submit until core answers.
    @MainActor
    static func startSearch(
        importer: Importer,
        importStore: ImportStore,
        key: Data,
        form: CandidateSearchState
    ) {
        let query = searchQuery(from: form)
        UnansweredCommand.task(counting: importer.unanswered) {
            do { try await importer.startCandidateSearch(key, query) }
            catch { importStore.reportFailure(error) }
        }
    }

    /// Re-ask the providers whose part of the candidate's search failed; the
    /// answers land on the stored search, which the pane draws. The importer
    /// counts the call among its unanswered commands from the click until
    /// core answers.
    @MainActor
    static func retrySearch(
        importer: Importer,
        importStore: ImportStore,
        key: Data
    ) {
        UnansweredCommand.task(counting: importer.unanswered) {
            do { try await importer.retryCandidateSearch(key) }
            catch { importStore.reportFailure(error) }
        }
    }

    /// The bridge query for the active tab: the general (artist/album),
    /// catalog-number, or barcode field set.
    @MainActor
    private static func searchQuery(
        from search: CandidateSearchState
    ) -> BridgeSearchQuery {
        switch search.activeTab {
        case .general:
            .general(artist: search.searchArtist, album: search.searchAlbum)
        case .catalogNumber:
            .catalogNumber(catalogNumber: search.searchCatalog)
        case .barcode:
            .barcode(barcode: search.searchBarcode)
        }
    }
}
