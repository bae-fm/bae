import AppKit
import ApplicationServices
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The window's sheets and popovers, which a test reads and clicks as it does
/// the window.
/// A control in a window over the main window (a system sheet, or a panel
/// such as a popover), with that window.
struct LayerControl {
    let window: NSWindow
    let node: AccessibilityTree.Node
}

/// Where in a layer's control a click lands.
enum LayerSpot {
    case middle
    /// Where a link's words begin, as `clickWords(of:)` clicks in the
    /// window.
    case wordsStart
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

    /// The words of `window`'s tree: its static texts and the names of its
    /// controls.
    func layerWords(in window: NSWindow) throws -> [String] {
        try AccessibilityTree.layerNodes(in: window)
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
                among: try AccessibilityTree.layerNodes(in: window),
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
                let nodes = try AccessibilityTree.layerNodes(in: window)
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

    /// Clicks `control`, in its panel, at `spot`.
    func press(_ control: LayerControl, at spot: LayerSpot = .middle) throws {
        let xOffset = spot == .wordsStart ? 8 - control.node.width / 2 : 0
        try HostedInput.click(
            control.node,
            in: control.window,
            xOffset: xOffset
        )
    }
}
