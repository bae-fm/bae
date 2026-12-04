import AppKit
import Testing

@testable import bae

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
        try await idleUntil("the search field to take the keys") {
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
        try await idleUntil("the search field to empty") {
            (window.firstResponder as? NSTextView)?.string.isEmpty == true
                && target.uiStore.searchResults == nil
        }
        try type(query)
    }

    /// Clicks the album result titled `title`: its row is a button named by
    /// its title and subtitle. The results list lays out again as results
    /// arrive, so the click waits for the row to stand where it stood at the
    /// idle before.
    func pickAlbumResult(_ title: String) async throws {
        try await pickResult(title) {
            try element(startingWith: "\($0),", as: .button)
                .map { frame(of: $0) }
                .map { CGPoint(x: $0.midX, y: $0.midY) }
        }
    }

    /// Clicks the track result titled `title`: its row lists its words, in
    /// the window, as the open detail's row of the track is not.
    func pickTrackResult(_ title: String) async throws {
        let bounds = CGRect(origin: .zero, size: window.frame.size)
        try await pickResult(title) { title in
            try texts().first { $0.text == title && bounds.contains($0.frame) }
                .map { CGPoint(x: $0.frame.midX, y: $0.frame.midY) }
        }
    }

    private func pickResult(
        _ title: String,
        at row: (String) throws -> CGPoint?
    ) async throws {
        var target: CGPoint?
        var before: CGPoint?
        try await idleUntil("the search results to list \(title) in place") {
            before = target
            target = try row(title)
            return target != nil && target == before
        }
        try click(at: try #require(target))
    }
}
