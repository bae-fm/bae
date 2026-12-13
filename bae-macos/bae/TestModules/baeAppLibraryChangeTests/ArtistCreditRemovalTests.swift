import AppKit
import ApplicationServices
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person opens the release editor on an album that three artists share,
/// opens the artist field's dropdown and presses ✕ on one credit, in a window
/// of the running app. Once the dropdown and the field show the removal,
/// neither names the removed artist, and both name the two that are left.
///
/// Spec, §2.3, the artist field of an editor: each credit row ends in ✕,
/// which removes the credit. It runs in this bundle for its library, which
/// holds the album the three artists share (bae-macos/test.sh).
@MainActor
@Suite("Removing a credit in the artist dropdown")
struct ArtistCreditRemovalTests {
    private static let album = "Album 20"
    private static let removed = "Guest Three"
    private static let kept = ["Guest One", "Guest Two"]

    @Test("The removed artist leaves the dropdown's rows and the field")
    func removedArtistLeavesTheDropdownAndTheField() async throws {
        try await GridWindow.open(.landscape) { run in
            defer { run.target.uiStore.dismissAllSheets() }
            let field = try await openEditor(in: run)
            try run.press(field)
            let dropdown = try await run.layerControl(
                named: "Remove \(Self.removed)",
                "the dropdown's ✕ on \(Self.removed)"
            )
            #expect(field.window !== dropdown.window)
            let rows = try run.layerWords(in: dropdown.window)
            for name in Self.kept {
                #expect(
                    rows.contains("Remove \(name)"),
                    "the dropdown lists no ✕ on \(name): \(rows)"
                )
            }

            try run.press(dropdown)
            // Core answers the change on the editor's reads a moment after
            // the press, so the screen is read once it shows the removal.
            try await run.settled(
                "the dropdown and the field to drop \(Self.removed)"
            ) {
                try [dropdown.window, field.window]
                    .allSatisfy { window in
                        try !run.layerWords(in: window)
                            .contains { $0.contains(Self.removed) }
                    }
            }

            let dropdownWords = try run.layerWords(in: dropdown.window)
            let fieldWords = try run.layerWords(in: field.window)
            for (shown, words) in [
                ("dropdown", dropdownWords), ("editor's field", fieldWords),
            ] {
                #expect(
                    !words.contains { $0.contains(Self.removed) },
                    "the \(shown) still names \(Self.removed): \(words)"
                )
                for name in Self.kept {
                    #expect(
                        words.contains { $0.contains(name) },
                        "the \(shown) lost \(name): \(words)"
                    )
                }
            }
        }
    }

    /// The person opens the album, chooses Edit… in its menu, and the
    /// release editor shows the artist field, which this returns.
    private func openEditor(in run: GridWindow) async throws -> LayerControl {
        var steps = 0
        while run.recording.card(Self.album) == nil, steps < 60 {
            try await run.scroll(by: 150)
            steps += 1
        }
        try await run.focus()
        _ = try await run.click(card: Self.album, then: .open)
        // The detail opens below the visible rows of a grid that keeps its
        // scroll: the person scrolls to its header.
        try await run.scroll(by: 300)
        // Each card has an Album options button too; the album's own is the
        // one inside its detail.
        let detail = try #require(run.recording.passes().last?.detail)
        let tree = try AccessibilityTree.read(
            of: run.window,
            subject: "the window"
        )
        let options = tree.nodes.first { node in
            detail.contains(run.frame(of: node))
                && run.names(node).contains("Album options")
        }
        try run.click(
            centerOf: try #require(
                options,
                "the detail \(detail) has no Album options"
            )
        )
        try await run.settled("the album menu to list Edit…") {
            OpenMenu.lines()?.contains { $0.accessibilityLabel() == "Edit…" }
                == true
        }
        let edit = try #require(
            OpenMenu.lines()?.first { $0.accessibilityLabel() == "Edit…" }
        )
        #expect(edit.accessibilityPerformPress())
        return try await run.layerControl(
            containing: Self.kept[0],
            "the release editor's artist field"
        )
    }
}

/// A control in a window over the main window (a system sheet, or a panel
/// such as a popover), with that window.
struct LayerControl {
    let window: NSWindow
    let node: AccessibilityTree.Node
}

extension GridWindow {
    /// The window's sheets and popovers, each after the one it opened from.
    /// A child window that is no panel (the title bar's own) is no layer, and
    /// the accessibility tree lists none of it.
    private func layers() -> [NSWindow] {
        func below(_ window: NSWindow) -> [NSWindow] {
            let sheet = window.attachedSheet.map { [$0] } ?? []
            return (sheet + (window.childWindows ?? []))
                .flatMap { [$0] + below($0) }
        }
        return below(window)
            .filter { ($0 is NSPanel || $0.isSheet) && $0.isVisible }
    }

    /// The elements of `window`'s tree, in points from `window`'s top left.
    /// The application lists no window for a sheet: a sheet's elements are
    /// in the tree of the window it covers, under the element that carries the
    /// sheet's identifier.
    func layerNodes(in window: NSWindow) throws -> [AccessibilityTree.Node] {
        guard var root = window.sheetParent else {
            return try AccessibilityTree.read(of: window, subject: "a layer")
                .nodes
        }
        while let parent = root.sheetParent { root = parent }
        let listed = try AccessibilityTree.listedWindow(
            root,
            subject: "a sheet's window"
        )
        let token = UUID().uuidString
        let previous = window.accessibilityIdentifier()
        window.setAccessibilityIdentifier(token)
        defer { window.setAccessibilityIdentifier(previous) }
        let sheet = try #require(
            try sheetElement(identified: token, of: listed.element),
            "the tree of \(root) lists no sheet \(window)"
        )
        var reader = AccessibilityTree.Reader(
            origin: CGPoint(
                x: listed.origin.x + window.frame.minX - root.frame.minX,
                y: listed.origin.y + root.frame.maxY - window.frame.maxY
            ),
            subject: "a sheet"
        )
        try reader.add(
            children: AccessibilityTree.Reader.children(
                of: sheet,
                subject: "a sheet"
            ),
            parent: nil
        )
        return reader.nodes
    }

    /// The sheet carrying `identifier` among the sheets of the window that
    /// `element` is: a window's element holds its sheet's, and that sheet's
    /// holds the sheet over it.
    private func sheetElement(
        identified identifier: String,
        of element: AXUIElement
    ) throws -> AXUIElement? {
        for child in try AccessibilityTree.Reader.children(
            of: element,
            subject: "a sheet's window"
        ) {
            // The tree can name an element the API reads nothing of
            // (`AccessibilityTree.Reader.add`), which is no sheet.
            var names: CFArray?
            if AXUIElementCopyAttributeNames(child, &names) == .apiDisabled {
                continue
            }
            guard
                try AccessibilityTree.Reader.string(child, kAXRoleAttribute)
                    == kAXSheetRole
            else { continue }
            if try AccessibilityTree.Reader.string(
                child,
                kAXIdentifierAttribute
            ) == identifier {
                return child
            }
            if let found = try sheetElement(identified: identifier, of: child) {
                return found
            }
        }
        return nil
    }

    /// The words of `window`'s tree: its static texts and the names of its
    /// controls.
    func layerWords(in window: NSWindow) throws -> [String] {
        try layerNodes(in: window)
            .flatMap { node in
                names(node) + [node.textWords].compactMap { $0 }
            }
    }

    /// The first enabled button, in a layer, for which `matches` holds of one
    /// of its names. A layer whose tree cannot be read fails the test with
    /// the read's error.
    private func layerButton(
        where matches: (String) -> Bool
    ) throws -> LayerControl? {
        for window in layers() {
            let node = try layerNodes(in: window)
                .first {
                    $0.role == Role.button.rawValue && $0.enabled
                        && names($0).contains(where: matches)
                }
            if let node {
                return LayerControl(window: window, node: node)
            }
        }
        return nil
    }

    /// Waits for a button of a layer that one of its names is `name`.
    func layerControl(named name: String, _ what: String) async throws
        -> LayerControl
    {
        try await layerControl(what) { $0 == name }
    }

    /// Waits for a button of a layer that one of its names contains `words`.
    func layerControl(containing words: String, _ what: String) async throws
        -> LayerControl
    {
        try await layerControl(what) { $0.contains(words) }
    }

    private func layerControl(
        _ what: String,
        where matches: @escaping (String) -> Bool
    ) async throws -> LayerControl {
        try await settled(what) { try layerButton(where: matches) != nil }
        return try #require(try layerButton(where: matches))
    }

    /// Clicks the middle of `control`, in its panel.
    func press(_ control: LayerControl) throws {
        try HostedInput.click(
            at: control.node.center(in: control.window),
            in: control.window
        )
    }
}
