import AppKit
import Testing

@testable import bae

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
            defer { run.target.uiStore.dismissAllModals() }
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
            openMenuLines()?.contains { $0.accessibilityLabel() == "Edit…" }
                == true
        }
        let edit = try #require(
            openMenuLines()?.first { $0.accessibilityLabel() == "Edit…" }
        )
        #expect(edit.accessibilityPerformPress())
        return try await run.layerControl(
            containing: Self.kept[0],
            "the release editor's artist field"
        )
    }

    /// The lines of the menu open now, if one is: bae's menu draws them in a
    /// panel of its own, each as an accessibility element.
    private func openMenuLines() -> [NSAccessibilityElement]? {
        for window in NSApp.windows {
            guard let content = window.contentView,
                content.accessibilityRole() == .menu
            else { continue }
            let lines = content.accessibilityChildren() as? [Any] ?? []
            return lines.compactMap { $0 as? NSAccessibilityElement }
        }
        return nil
    }
}

/// A control in a panel that bae draws over the window (a sheet, a
/// popover), with the panel.
struct LayerControl {
    let window: NSWindow
    let node: AccessibilityTree.Node
}

extension GridWindow {
    /// The window's sheets and popovers, each panel after the one it opened
    /// from.
    private func layers() -> [NSWindow] {
        func below(_ window: NSWindow) -> [NSWindow] {
            (window.childWindows ?? []).flatMap { [$0] + below($0) }
        }
        return below(window)
    }

    /// The elements of `window`'s tree.
    func layerNodes(in window: NSWindow) throws -> [AccessibilityTree.Node] {
        try AccessibilityTree.read(of: window, subject: "a layer").nodes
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
    /// of its names.
    private func layerButton(
        where matches: (String) -> Bool
    ) -> LayerControl? {
        for window in layers() {
            guard let nodes = try? layerNodes(in: window) else { continue }
            if let node = nodes.first(where: { node in
                node.role == Role.button.rawValue && node.enabled
                    && names(node).contains(where: matches)
            }) {
                return LayerControl(window: window, node: node)
            }
        }
        return nil
    }

    /// Waits for a button of a layer that one of its names is `name`.
    func layerControl(named name: String, _ what: String) async throws
        -> LayerControl
    {
        try await settled(what) { layerButton { $0 == name } != nil }
        return try #require(layerButton { $0 == name })
    }

    /// Waits for a button of a layer that one of its names contains `words`.
    func layerControl(containing words: String, _ what: String) async throws
        -> LayerControl
    {
        try await settled(what) {
            layerButton { $0.contains(words) } != nil
        }
        return try #require(layerButton { $0.contains(words) })
    }

    /// Clicks the middle of `control`, in its panel.
    func press(_ control: LayerControl) throws {
        try HostedInput.click(
            at: control.node.center(in: control.window),
            in: control.window
        )
    }
}
