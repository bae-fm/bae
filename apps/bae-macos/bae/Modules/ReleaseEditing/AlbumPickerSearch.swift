import BaeKit
import BaeKitConcurrency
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
    /// The albums the last read found. They stay until the next text's read
    /// answers.
    private(set) var results: [BridgeAlbumSearchResult] = []
    /// Why the read failed, in place of its albums.
    private(set) var error: DisplayError?

    /// What the search reads while the picker is open.
    private var opened: (search: AlbumSearchOpener, clock: DebounceClock)?
    /// The text typed last, through its pause and its read.
    private let reading = CancellableTaskSlot()

    /// Search through `search`, for the text already typed if there is one.
    func open(search: @escaping AlbumSearchOpener, clock: DebounceClock) {
        opened = (search, clock)
        follow()
    }

    /// End the read: the picker is closing. The albums it found stay.
    func close() {
        opened = nil
        reading.cancel()
    }

    /// Once typing pauses, follow the albums the text finds until the text
    /// changes or the picker closes.
    private func follow() {
        reading.cancel()
        error = nil
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            results = []
            return
        }
        guard let opened else { return }
        reading.replace { [weak self] in
            do {
                try await opened.clock.sleep(for: Self.pause)
                // A pause that ended before the cancel throws nothing.
                try Task.checkCancellation()
            }
            catch {
                return
            }
            let found = ScreenSubscription(
                opened.search(trimmed),
                onValue: { rows in
                    self?.results = rows
                    self?.error = nil
                },
                onError: { error in
                    self?.results = []
                    self?.error = DisplayError(error)
                }
            )
            await Task.untilCancelled()
            found.stop()
        }
    }
}
