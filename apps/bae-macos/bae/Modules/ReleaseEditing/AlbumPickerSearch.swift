import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Observation

/// The text typed in the album picker's field, and the search of the
/// library's albums that follows it once typing pauses.
///
/// Each new text starts its search as it is set. SwiftUI runs a view's
/// `onChange` and `task(id:)` only a few times in one display frame and drops
/// the later changes, so of letters that arrive together the last would not
/// reach the search.
@MainActor
@Observable
final class AlbumPickerSearch {
    /// How long typing pauses before the library is searched.
    static let pause: Duration = .milliseconds(200)

    /// The text as the person typed it.
    var text = "" {
        didSet {
            if text != oldValue { follow() }
        }
    }
    /// The albums the text finds, or why their read failed. The albums stay
    /// until the next text's read answers.
    let albums = AsyncSubscriptionReader<[BridgeAlbumSearchResult]>()

    /// What the search reads while the picker is open.
    private struct Opened {
        let search: AlbumSearchOpener
        let clock: DebounceClock
        let unanswered: UnansweredCount?
    }

    private var opened: Opened?
    /// The read of the text typed last, through its pause.
    private let pending = CancellableTaskSlot()

    /// Search through `search`, for the text already typed if there is one.
    func open(
        search: @escaping AlbumSearchOpener,
        clock: DebounceClock,
        counting unanswered: UnansweredCount?
    ) {
        opened = Opened(
            search: search,
            clock: clock,
            unanswered: unanswered
        )
        follow()
    }

    /// End the search: the picker is closing.
    func close() {
        opened = nil
        endRead()
    }

    /// Once typing pauses, follow the albums the text finds until the text
    /// changes or the picker closes.
    private func follow() {
        endRead()
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            albums.close()
            return
        }
        guard let opened else { return }
        let albums = albums
        pending.replace(after: Self.pause, on: opened.clock.clock) {
            albums.open(
                counting: opened.unanswered,
                // Make the read on the main thread, so that its answers come
                // in the same order from run to run.
                { @MainActor in opened.search(trimmed) },
                // The picker draws the failure that the reader keeps.
                onError: { _ in }
            )
        }
    }

    /// End the read. The albums it found stay, unless it failed.
    private func endRead() {
        pending.cancel()
        if albums.failure == nil {
            albums.suspend()
        }
        else {
            albums.close()
        }
    }
}
