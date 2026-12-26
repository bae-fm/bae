import AppKit
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// How a person-page test picks a person and reads what the page shows.
extension HarnessWindow {
    /// Picks the person named `row` in the list, as setup, and returns once
    /// their page lists a heading that starts with `heading`.
    func pickPerson(_ row: String, showing heading: String) async throws {
        try press(row)
        try await settled("the page of \(row) to show \(heading)") {
            try listsHeading(heading)
        }
    }

    /// Whether a static text or an element's name of the window starts with
    /// `words`.
    func listsHeading(_ words: String) throws -> Bool {
        try layerWords(in: window).contains { $0.hasPrefix(words) }
    }
}
