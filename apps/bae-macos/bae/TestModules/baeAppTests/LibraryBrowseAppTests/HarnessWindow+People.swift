import AppKit
import Testing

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

    /// The point in the middle of the page's menu button, named More.
    func moreMenuPoint() throws -> CGPoint {
        let menus = try elements(of: .popUpButton) + elements(of: .button)
        let more = try #require(
            menus.first { names($0).contains("More") },
            "the page lists no More menu: \(buttonNames())"
        )
        return frame(of: more).center
    }

    /// Chooses `line` in the page's menu, as the person does.
    func chooseFromPageMenu(_ line: String) async throws {
        try await choose(line, fromMenuAt: try moreMenuPoint())
    }

    /// The person's editor, opened as setup from the page's menu, once it has
    /// read the person.
    func openPersonEditor() async throws -> NSWindow {
        try await chooseFromPageMenu("Edit…")
        let sheet = try await openSheet()
        try await settled("the editor to list the person's other names") {
            try layerWords(in: sheet).contains("Other names")
        }
        return sheet
    }

    /// Presses the Back of the Library's heading.
    func pressBack() throws {
        try pressElement { $0.hasPrefix("Back") }
    }
}
