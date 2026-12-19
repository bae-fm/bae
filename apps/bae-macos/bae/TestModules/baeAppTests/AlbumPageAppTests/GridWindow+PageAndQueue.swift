import AppKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

extension GridWindow {
    /// Opens the side pane on the queue, as the test's setup.
    func openQueue() async throws {
        target.uiStore.openSidePane(.queue)
        try await settled("the queue to show") {
            try lists("Queue is empty") || lists("Up next")
        }
    }

    /// The titles of `album`'s four tracks, in order.
    func tracks(of album: String) -> [String] {
        (1...4).map { "\(album) Track \($0)" }
    }

    /// Whether the open page's row of the track `title` carries the mark of
    /// the playing track.
    func pageMarksPlaying(_ title: String) throws -> Bool {
        try pageMarks(title, "Now playing")
    }

    /// Whether the open page's row of the track `title` carries the mark of
    /// the paused track.
    func pageMarksPaused(_ title: String) throws -> Bool {
        try pageMarks(title, "Paused")
    }

    /// Whether an element on the line of the open page's row of the track
    /// `title`, its lead included, is named `mark`.
    private func pageMarks(_ title: String, _ mark: String) throws -> Bool {
        let nodes = try pageNodes()
        guard
            let row = nodes.first(where: { $0.textWords == title })
        else { return false }
        return nodes.contains {
            names($0).contains(mark)
                && abs(frame(of: $0).midY - frame(of: row).midY) < 20
        }
    }

    /// The names of the elements on the line of the open page's row of the
    /// track `title`.
    func rowNames(_ title: String) throws -> [String] {
        let nodes = try pageNodes()
        let row = try #require(
            nodes.first { $0.textWords == title },
            "the page lists no track \(title)"
        )
        let line = frame(of: row).midY
        // The row's other column holds other tracks on the same line.
        let start = frame(of: row).minX
        let next =
            nodes.filter {
                abs(frame(of: $0).midY - line) < 20
                    && ($0.textWords?.contains(" Track ") ?? false)
                    && frame(of: $0).minX > start
            }
            .map { frame(of: $0).minX }.min() ?? .infinity
        return
            nodes.filter {
                abs(frame(of: $0).midY - line) < 20
                    && frame(of: $0).minX >= start
                    && frame(of: $0).minX < next
            }
            .flatMap(names)
    }

    /// Clicks the now-playing bar's Pause: the Pause outside the open page,
    /// since the playing row's lead names a Pause button too.
    func pressBarPause() throws {
        let page = try pageFrame()
        let outside = try nodes()
            .filter {
                !page.contains(frame(of: $0).center)
            }
        try click(centerOf: enabledElement(named: "Pause", among: outside))
    }

    /// Command-clicks the open page's rows of `titles`, which picks them.
    func pick(_ titles: [String]) async throws {
        for title in titles {
            let row = try await pageText(title)
            try queuedClick(at: row.center, modifiers: .command)
            try await settled("the row of \(title) to be picked")
        }
    }
}
