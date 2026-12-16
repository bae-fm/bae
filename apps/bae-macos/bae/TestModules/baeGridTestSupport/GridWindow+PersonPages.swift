import AppKit
import ApplicationServices
import BaeKit
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// How a person-page interaction test sets up its window and reads what the
/// page shows.
extension GridWindow {
    /// Shows the list of `mode` once it lists the person named `row`, and puts
    /// back what the test picks in it when the window closes.
    func showPeople(_ mode: LibraryBrowserMode, listing row: String)
        async throws
    {
        let session = session
        afterwards {
            session.goBack(.endSeeAll)
            session.goBack(.clearArtistPick)
            session.goBack(.clearComposerPick)
        }
        target.uiStore.setLibraryBrowserMode(mode)
        try await settled("the \(mode) list to show \(row)") {
            try element(named: row, as: .button) != nil
        }
    }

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
        try shownNames().contains { $0.hasPrefix(words) }
    }

    /// The words of the window's static texts and the names of its elements.
    func shownNames() throws -> [String] {
        try layerWords(in: window)
    }

    /// What the window's accessibility tree lists, for a failure to say what
    /// the screen showed, or why the tree could not be read.
    func shownWords() -> String {
        do {
            return try AccessibilityTree.read(of: window, subject: "the window")
                .nodes
                .map {
                    "\($0.role): \(names($0) + [$0.textWords].compactMap { $0 })"
                }
                .joined(separator: "\n")
        }
        catch {
            return "the window's tree could not be read: \(error)"
        }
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

    /// The sheet attached to the window, once one shows.
    func openSheet() async throws -> NSWindow {
        try await settled("a sheet to open") { window.attachedSheet != nil }
        return try #require(window.attachedSheet)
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

    /// Gives the text field of `sheet` named `name` the keys.
    func focusField(of sheet: NSWindow, named name: String) async throws {
        let nodes = try AccessibilityTree.layerNodes(in: sheet)
        let field = try #require(
            nodes.first {
                $0.role == Role.textField.rawValue && names($0).contains(name)
            },
            "the sheet lists no field \(name): \(nodes.flatMap(names))"
        )
        try press(LayerControl(window: sheet, node: field))
        try await focus(sheet)
        try await settled("the field \(name) to take the keys") {
            (sheet.firstResponder as? NSTextView)?.isFieldEditor == true
        }
    }

    /// Clicks the text field of `sheet` named `name` and types `text` in it,
    /// as setup.
    func type(
        _ text: String,
        intoFieldOf sheet: NSWindow,
        named name: String
    ) async throws {
        try await focusField(of: sheet, named: name)
        let editor = try #require(sheet.firstResponder as? NSTextView)
        editor.insertText(text, replacementRange: editor.selectedRange())
        try await settled("the field \(name) to show \(text)")
    }

    /// The enabled button of `sheet` named `name`, when it lists one.
    func enabledLayerControl(named name: String, in sheet: NSWindow) throws
        -> AccessibilityTree.Node?
    {
        enabledControl(
            of: .button,
            among: try AccessibilityTree.layerNodes(in: sheet),
            named: { $0 == name }
        )
    }

    /// Presses the enabled control of `role` for which `matches` holds of
    /// its label or title through the accessibility API, in the app's own
    /// process, as an assistive client does: SwiftUI's native buttons take no
    /// synthetic click.
    func pressElement(
        of role: Role = .button,
        named matches: @escaping (String) -> Bool
    ) throws {
        var seen: [String] = []
        func find(_ element: Any) -> NSObject? {
            guard let element = element as? NSObject else { return nil }
            func read(_ key: String) -> Any? {
                element.responds(to: NSSelectorFromString(key))
                    ? element.value(forKey: key) : nil
            }
            let names = ["accessibilityLabel", "accessibilityTitle"]
                .compactMap { read($0) as? String }
            let found = read("accessibilityRole") as? String
            if found == role.rawValue {
                seen += names
                if read("isAccessibilityEnabled") as? Bool
                    != false, names.contains(where: matches)
                {
                    return element
                }
            }
            let children = read("accessibilityChildren")
            for child in children as? [Any] ?? [] {
                if let found = find(child) { return found }
            }
            return nil
        }
        let element = try #require(
            window.contentView.flatMap(find),
            "the window lists no enabled \(role) of that name: \(seen)"
        )
        // The element answers whether it pressed; the screen shows the rest.
        _ = element.perform(NSSelectorFromString("accessibilityPerformPress"))
    }

    /// Presses the Back of the Library's heading.
    func pressBack() throws {
        try pressElement { $0.hasPrefix("Back") }
    }
}
