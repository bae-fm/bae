import AppKit
import Testing

@testable import bae
@testable import baeAppTestSupport

/// The title bar's search field, driven with keys.
extension GridWindow {
    /// Whether the window's keys go to a text field's editor.
    var isEditingText: Bool {
        (window.firstResponder as? NSTextView)?.isFieldEditor == true
    }

    /// Focuses the search field with View ▸ Search's key, and returns once
    /// the field takes the keys.
    func focusSearchField() async throws {
        try await focus()
        if !isEditingText { try key(.slash) }
        try await settled("the search field to take the keys") {
            isEditingText
        }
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
                && target.uiStore.searchResults == nil
        }
        try type(query)
    }

    /// Where the result titled `title` stands, once the search results list
    /// it in place: its row is a button named by its title, alone or before
    /// what its subtitle says, as the open detail's row of a track is not.
    /// The results list lays out again as results arrive, so the row has to
    /// stand where it stood at the idle before.
    func resultPoint(_ title: String) async throws -> CGPoint {
        var target: CGPoint?
        var before: CGPoint?
        try await settled("the search results to list \(title) in place") {
            before = target
            target = try elements(of: .button)
                .first { node in
                    names(node)
                        .contains { $0 == title || $0.hasPrefix("\(title),") }
                }
                .map { frame(of: $0) }
                .map { CGPoint(x: $0.midX, y: $0.midY) }
            return target != nil && target == before
        }
        return try #require(target)
    }

    /// Clicks the result titled `title` (`resultPoint`).
    func pickResult(_ title: String) async throws {
        try click(at: try await resultPoint(title))
    }
}
