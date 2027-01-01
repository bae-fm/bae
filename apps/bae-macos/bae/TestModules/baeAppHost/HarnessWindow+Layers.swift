import AppKit
import ApplicationServices
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A control in a window over the test's window (a system sheet, or a panel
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

/// The window's sheets and popovers, which a test reads and clicks as it does
/// the window.
extension HarnessWindow {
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

    /// The popover open over the window, while one shows.
    var popover: NSWindow? {
        window.childWindows?
            .first { $0 is NSPanel && $0.isVisible && $0.frame.width > 0 }
    }

    /// The words of `window`'s tree: its static texts and the names of its
    /// controls.
    func layerWords(in window: NSWindow) throws -> [String] {
        try AccessibilityTree.layerNodes(in: window)
            .flatMap(words)
    }

    /// The text field of `sheet` that shows `value`.
    func textField(showing value: String, in sheet: NSWindow) throws
        -> LayerControl
    {
        let node = try #require(
            try AccessibilityTree.layerNodes(in: sheet)
                .first { node in
                    guard case .text(let text) = node.value else {
                        return false
                    }
                    return node.role == "AXTextField" && text == value
                },
            "no field shows \(value)"
        )
        return LayerControl(window: sheet, node: node)
    }

    /// The words of `alert`, with plain spaces where it keeps two words on
    /// one line.
    func alertWords(in alert: NSWindow) throws -> [String] {
        try layerWords(in: alert)
            .map { $0.replacingOccurrences(of: "\u{00a0}", with: " ") }
    }

    /// Expects the alert over `host`, or else over the window's innermost
    /// sheet, to say `words`, presses its OK and waits for it to close.
    func closeAlert(saying words: String, over host: NSWindow? = nil)
        async throws
    {
        let sheet =
            if let host { host.attachedSheet }
            else { questionPanel }
        let alert = try #require(sheet)
        let shown = try alertWords(in: alert)
        #expect(shown.contains { $0.contains(words) }, "\(shown)")
        HostedInput.press(try button("OK", of: alert))
        try await settled("the alert to close") { alert.sheetParent == nil }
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
        try await layerControl("a layer to show \(words)") {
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
    }

    /// Waits for a button of a layer that one of its names is `name`.
    func layerControl(named name: String, _ what: String) async throws
        -> LayerControl
    {
        try await layerControl(what) { try layerButton { $0 == name } }
    }

    /// Waits for a button of a layer that one of its names contains `words`.
    func layerControl(containing words: String, _ what: String) async throws
        -> LayerControl
    {
        try await layerControl(what) {
            try layerButton { $0.contains(words) }
        }
    }

    /// Waits until `find` finds a control in a layer, and returns that control.
    private func layerControl(
        _ what: String,
        _ find: () throws -> LayerControl?
    ) async throws -> LayerControl {
        try await settled(what)
        for layer in layers() where !layer.isSheet {
            try await Wait.untilListed(layer)
        }
        var control: LayerControl?
        try await settled(what) {
            control = try find()
            return control != nil
        }
        return try #require(control)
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

    /// The sheet attached to `host`, or else to the test's window, once one
    /// shows.
    func openSheet(
        over host: NSWindow? = nil,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws -> NSWindow {
        let parent = host ?? window
        try await settled("a sheet to open", file: file, line: line) {
            parent.attachedSheet != nil
        }
        return try #require(parent.attachedSheet)
    }

    /// The popover over the window, once one shows and the accessibility API
    /// lists it, so that a test can read it.
    @discardableResult
    func openPopover(
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws -> NSWindow {
        try await settled("a popover to open", file: file, line: line) {
            popover != nil
        }
        let opened = try #require(popover)
        try await Wait.untilListed(opened, file: file, line: line)
        return opened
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

    /// The enabled button of `sheet` named `name`, which it must list, as a
    /// control to press.
    func listedControl(named name: String, in sheet: NSWindow) throws
        -> LayerControl
    {
        let node = try #require(
            try enabledLayerControl(named: name, in: sheet)
        )
        return LayerControl(window: sheet, node: node)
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
}
