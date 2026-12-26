import BaeKitServices
import MacServices
import Observation

/// What the title bar's search field holds, which the search card empties.
///
/// Each new text moves the library's search as it is set. SwiftUI runs a
/// view's `onChange` only a few times in one display frame and drops the later
/// changes, so of letters that arrive together the last would not reach the
/// search.
///
/// Blank text empties the search, which closes its card in the same update: a
/// card left open would show again as the next results arrive, also after the
/// field lost the keyboard.
@MainActor
@Observable
final class TitleBarSearch {
    var text: String {
        didSet {
            if text != oldValue { search() }
        }
    }

    /// The library's projections and the card's state once the bar opens the
    /// search.
    @ObservationIgnored
    private var opened: (projections: LibraryProjectionStore, ui: UiStore)?

    init(text: String = "") {
        self.text = text
    }

    /// Move the search of `projections` with the text, from the text there is
    /// now, and close the card in `ui` when there are no results to show.
    func open(_ projections: LibraryProjectionStore, ui: UiStore) {
        opened = (projections, ui)
        search()
    }

    private func search() {
        guard let opened else { return }
        opened.projections.activateSearch(text)
        if opened.projections.search.value == nil {
            opened.ui.showSearchPopover = false
        }
    }
}
