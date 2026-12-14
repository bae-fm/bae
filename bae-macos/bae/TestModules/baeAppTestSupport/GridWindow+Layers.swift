import AppKit
import ApplicationServices
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// The window's sheets and popovers, which a test reads and clicks as it does
/// the window.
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

    /// The elements of `window`, in points from the top left of the window
    /// whose tree lists them (`sheetRoot`): the application lists no window
    /// for a sheet, whose elements are in the tree of the window it covers.
    func layerNodes(in window: NSWindow) throws -> [AccessibilityTree.Node] {
        let listing = window.sheetRoot
        let nodes = try AccessibilityTree.read(of: listing, subject: "a layer")
            .nodes
        // How many sheets lead from the listing window to this one. Each
        // sheet's element holds the element of the sheet over it, so the tree
        // lists the sheets in that order.
        let depth = sequence(first: window, next: \.sheetParent)
            .count { $0.isSheet }
        guard depth > 0 else { return nodes }
        let sheets = nodes.indices.filter { nodes[$0].role == kAXSheetRole }
        let sheet = try #require(
            sheets.count >= depth ? sheets[depth - 1] : nil,
            "the tree of \(listing) lists no sheet \(window)"
        )
        // Each element comes after the one that holds it.
        var inside: Set<Int> = [sheet]
        for index in nodes.indices {
            if let parent = nodes[index].parent, inside.contains(parent) {
                inside.insert(index)
            }
        }
        return inside.subtracting([sheet]).sorted().map { nodes[$0] }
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
            if let node = enabledControl(
                of: .button,
                among: try layerNodes(in: window),
                named: matches
            ) {
                return LayerControl(window: window, node: node)
            }
        }
        return nil
    }

    /// Waits for an element of the sheet or popover over the window that
    /// reads or is named `words`, a link or a text among them.
    func layerElement(_ words: String) async throws -> LayerControl {
        func found() throws -> LayerControl? {
            for window in layers() {
                let nodes = try layerNodes(in: window)
                if let node = nodes.first(where: {
                    $0.textWords == words || names($0).contains(words)
                }) {
                    return LayerControl(window: window, node: node)
                }
            }
            return nil
        }
        try await settled("a layer to show \(words)") { try found() != nil }
        return try #require(try found())
    }

    /// Clicks a link's element of a layer where its words begin, as
    /// `clickWords(of:)` does in the window.
    func pressWords(_ control: LayerControl) throws {
        let listing = control.window.sheetRoot
        let middle = control.node.center(in: listing)
        let onScreen = listing.convertPoint(
            toScreen: NSPoint(
                x: middle.x - control.node.width / 2 + 8,
                y: middle.y
            )
        )
        try HostedInput.click(
            at: control.window.convertPoint(fromScreen: onScreen),
            in: control.window
        )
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
        let listing = control.window.sheetRoot
        let onScreen = listing.convertPoint(
            toScreen: control.node.center(in: listing)
        )
        try HostedInput.click(
            at: control.window.convertPoint(fromScreen: onScreen),
            in: control.window
        )
    }
}
