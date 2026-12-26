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

    /// The person's pictures sheet, opened as setup from their editor.
    func openPersonPictures() async throws -> NSWindow {
        let editor = try await openPersonEditor()
        try press(
            try await layerControl(
                named: "Browse sources…",
                "the editor's Browse sources…"
            )
        )
        return try await openSheet(over: editor)
    }

    /// The tiles of the pictures sheet `sheet` that are named `name`, in the
    /// order the sheet lists them.
    func pictureTiles(named name: String, in sheet: NSWindow) throws
        -> [AccessibilityTree.Node]
    {
        try AccessibilityTree.layerNodes(in: sheet)
            .filter {
                $0.role == NSAccessibility.Role.button.rawValue
                    && $0.names.contains(name)
            }
    }

    /// The scroll view of the artists or composers list, which comes before
    /// the page's in the window.
    func browseListScroll() throws -> NSScrollView {
        try #require(
            window.contentView?.firstDescendant(ofType: NSScrollView.self)
        )
    }
}

/// What a test of the person's editor reads and opens in it.
extension HarnessWindow {
    /// How many other names the editor lists, each in a field.
    func otherNameFields(in editor: NSWindow) throws -> Int {
        try AccessibilityTree.layerNodes(in: editor)
            .filter { names($0).contains("Other name") }
            .count
    }

    /// The pictures `editor` shows as kept in the library, in order.
    func keptPictures(in editor: NSWindow) throws -> [AccessibilityTree.Node] {
        try AccessibilityTree.layerNodes(in: editor)
            .filter {
                $0.role == NSAccessibility.Role.image.rawValue
                    && names($0).contains("Kept in your library")
            }
    }

    /// The Link MusicBrainz… sheet, opened as setup from `editor`, once it
    /// lists the artists the catalog found.
    func openLinkSheet(over editor: NSWindow) async throws -> NSWindow {
        try press(
            try await layerControl(
                containing: "Link MusicBrainz",
                "the editor's Link MusicBrainz…"
            )
        )
        let sheet = try await openSheet(over: editor)
        try await settled("the sheet to list the found artists") {
            try layerWords(in: sheet)
                .contains { $0.contains("the test group") }
        }
        return sheet
    }

    /// The pop-up of `editor` whose closed button shows `value`.
    func popUp(showing value: String, in editor: NSWindow) throws
        -> LayerControl
    {
        let node = try #require(
            try AccessibilityTree.layerNodes(in: editor)
                .first {
                    $0.role == NSAccessibility.Role.popUpButton.rawValue
                        && $0.valueWords == value
                },
            "no pop-up shows \(value)"
        )
        return LayerControl(window: editor, node: node)
    }

    /// The radio button of `sheet` named `name`, such as a language of the
    /// editor or a name of the merge's question.
    func radio(_ name: String, in sheet: NSWindow) throws -> LayerControl {
        let node = try #require(
            try AccessibilityTree.layerNodes(in: sheet)
                .first {
                    $0.role == NSAccessibility.Role.radioButton.rawValue
                        && names($0).contains(name)
                },
            "no choice is named \(name)"
        )
        return LayerControl(window: sheet, node: node)
    }
}
