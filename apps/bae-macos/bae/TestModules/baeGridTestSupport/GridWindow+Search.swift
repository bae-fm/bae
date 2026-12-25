import AppKit
import BaeKitServices
import BaeKitStore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport

/// The title bar's search field, driven with keys.
extension GridWindow {
    /// Focuses the search field with View ▸ Search's key, and returns once
    /// the field takes the keys.
    func focusSearchField() async throws {
        try await focus()
        if !isEditingText { try key(.slash) }
        try await settled("the search field to take the keys") {
            isEditingText
        }
    }

    /// What the fake library's live search last delivered.
    var searchResults: SearchResults? {
        app.service.libraryProjectionStoreForTesting.search.value
    }

    /// Types `query` into the search field, in place of what an earlier query
    /// left there: the field is emptied first, so that the results of the new
    /// query open again.
    func search(for query: String) async throws {
        try await focusSearchField()
        try key(.a, modifiers: .command)
        try key(.delete)
        try await settled("the search field to empty") {
            (window.firstResponder as? NSTextView)?.string.isEmpty == true
                && searchResults == nil
        }
        try type(query)
    }
}
