import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// The panels of the layers that bae draws over a window (`MacLayer`), which
/// the tests read where the layer's controls live.
@MainActor
enum LayerPanels {
    /// The panel of the layer on top of `modals`, once `count` layers are
    /// showing and the accessibility API lists it, so that a test can read it.
    static func top(
        _ modals: ModalWindows,
        count: Int = 1
    ) async throws -> NSPanel {
        try await SnapshotTestSupport.untilWindows {
            modals.panels.count >= count
        }
        let panel = try #require(modals.panels.last)
        try await Wait.untilListed(panel)
        return panel
    }

    /// Waits until something in `panel` has the keyboard focus, which a layer's
    /// content takes as it appears.
    static func focused(_ panel: NSPanel) async throws {
        try await SnapshotTestSupport.untilWindows {
            try AccessibilityTree.read(of: panel, subject: "layer").nodes
                .contains { $0.focused == true }
        }
    }

    /// Waits until no layer is showing.
    static func closed(_ modals: ModalWindows) async throws {
        try await SnapshotTestSupport.untilWindows {
            modals.panels.isEmpty
        }
    }

    /// The panel's content view, which hosts what the layer draws.
    static func content(of panel: NSPanel) throws -> NSView {
        try #require(panel.contentView)
    }
}

@MainActor
extension AccessibilityTree {
    /// The elements of `window`, in points from the top left of the window
    /// whose tree lists them (`sheetRoot`): the application lists no window
    /// for a sheet, whose elements are in the tree of the window it covers.
    static func layerNodes(in window: NSWindow) throws -> [AccessibilityTree
        .Node]
    {
        let listing = window.sheetRoot
        let nodes = try read(of: listing, subject: "a layer")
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
}
