import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Observation

/// The name typed in the artist field's dropdown, and the two searches that
/// follow it: the library's, its own live query, and the catalogs', which
/// starts once typing pauses.
///
/// Each new text starts the searches itself. SwiftUI runs a view's `onChange`
/// and `task(id:)` only a few times in one display frame and drops the later
/// changes, so of letters that arrive together the last would reach neither
/// search.
@MainActor
@Observable
final class PeopleSearches {
    /// What the searches read while the dropdown is open.
    private struct Opened {
        let library: ArtistSearchResults
        let sources: PersonSources
        let clock: DebounceClock
        let unanswered: UnansweredCount?
    }

    /// How long typing pauses before the catalogs are asked: each ask is a
    /// request to a service that limits how often bae may ask.
    static let catalogPause: Duration = .milliseconds(500)

    /// The text as the person typed it.
    var text: String {
        didSet {
            opened?.library.search(text)
            if name != Self.name(in: oldValue) { askCatalogs() }
        }
    }
    /// What the catalogs answer for the name.
    let catalogs = AsyncSubscriptionReader<BridgeCatalogPeopleState>()

    private var opened: Opened?
    /// The catalogs' search for the name typed last, through its pause.
    private let catalogSearch = CancellableTaskSlot()

    init(text: String) {
        self.text = text
    }

    /// The library's search; nil until the dropdown opens it.
    var library: ArtistSearchResults? { opened?.library }

    /// The name that the text gives.
    var name: String { Self.name(in: text) }

    private static func name(in text: String) -> String {
        text.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    /// Open both searches, for the name already typed if there is one.
    func open(
        library: @escaping ArtistSearchOpener,
        sources: PersonSources,
        clock: DebounceClock,
        counting unanswered: UnansweredCount?
    ) {
        let results = ArtistSearchResults(open: library, clock: clock.clock)
        opened = Opened(
            library: results,
            sources: sources,
            clock: clock,
            unanswered: unanswered
        )
        guard !name.isEmpty else { return }
        results.search(text)
        askCatalogs()
    }

    /// End both searches: the dropdown is closing. The library's people stay,
    /// so the dropdown draws them until it is gone.
    func close() {
        opened?.library.close()
        catalogSearch.cancel()
        catalogs.close()
    }

    /// Ask the catalogs for the people listed under the name once typing has
    /// paused, or stop asking when nothing is typed. The answer for the name
    /// typed before ends at once, so the loading row stands in its place
    /// through the pause.
    private func askCatalogs() {
        catalogs.close()
        catalogSearch.cancel()
        guard let opened, !name.isEmpty else { return }
        let name = name
        let catalogs = catalogs
        catalogSearch.replace {
            do {
                try await opened.clock.sleep(for: Self.catalogPause)
                // A pause that ended before the cancel throws nothing.
                try Task.checkCancellation()
            }
            catch {
                return
            }
            let sources = opened.sources
            catalogs.open(
                counting: opened.unanswered,
                { try await sources.catalogPeople(name) },
                // The dropdown draws the failure that the reader keeps.
                onError: { _ in }
            )
        }
    }
}
