import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Text the person copies: an address with its Copy button, and a selectable
/// file name.
@MainActor
@Suite("Copy text")
struct MacCopyTextTests {
    private static let address = "http://192.168.1.20:4533"
    private static let network = "(Wi-Fi)"
    private static let size = NSSize(width: 360, height: 80)

    @Test("the Copy control writes plain text on a click")
    func copyControlWritesPlainTextOnClick() async throws {
        let text = "  First line\nCafé ✓  "
        let previous = "Clipboard before the click"
        let pasteboard = NSPasteboard.withUniqueName()
        defer { pasteboard.releaseGlobally() }
        try #require(Pasteboard.copy(previous, to: pasteboard))
        let counter = ViewWorkCounter()

        try await hosting(
            HoverCopyText(text: text) {
                Pasteboard.copy($0, to: pasteboard)
            },
            counter: counter
        ) { window, host in
            let copy = try node(named: "Copy", in: window)
            counter.startInteraction()
            try hover(copy, in: window, host: host)
            try await SnapshotTestSupport.settle(host)
            #expect(pasteboard.string(forType: .string) == previous)
            #expect(
                counter.bodyRuns == [
                    "HoverCopyText": 1, "MacCopyText": 1,
                    "IconHoverButtonStyle.Hovering": 1,
                ]
            )

            counter.startInteraction()
            try HostedInput.click(copy, in: window)
            try await SnapshotTestSupport.settle(host)

            #expect(pasteboard.pasteboardItems?.count == 1)
            #expect(pasteboard.string(forType: .string) == text)
            // The button's pressed look, at the press and at the release.
            #expect(counter.bodyRuns == ["IconHoverButtonStyle.Hovering": 2])
        }
    }

    @Test(
        "an address keeps its geometry and Copy leaves out the network's name"
    )
    func copyAddressKeepsItsGeometryAndExcludesTheNetworkLabel()
        async throws
    {
        let pasteboard = NSPasteboard.withUniqueName()
        defer { pasteboard.releaseGlobally() }
        let counter = ViewWorkCounter()
        try await hosting(
            HoverCopyText(text: Self.address, after: Self.network) {
                Pasteboard.copy($0, to: pasteboard)
            },
            counter: counter
        ) { window, host in
            @MainActor
            func places() throws -> [CGRect] {
                try [
                    node(named: Self.address, in: window),
                    node(named: "Copy", in: window),
                ]
                .map {
                    CGRect(x: $0.x, y: $0.y, width: $0.width, height: $0.height)
                }
            }
            let resting = try places()
            let undrawn = try SnapshotTestSupport.picture(of: host)

            counter.startInteraction()
            try hover(
                node(named: Self.address, in: window),
                in: window,
                host: host
            )
            try await SnapshotTestSupport.settle(host)
            // The button shows, and nothing moves.
            #expect(try SnapshotTestSupport.picture(of: host) != undrawn)
            #expect(try places() == resting)
            #expect(pasteboard.string(forType: .string) == nil)
            #expect(counter.bodyRuns == ["HoverCopyText": 1, "MacCopyText": 1])

            let copy = try node(named: "Copy", in: window)
            counter.startInteraction()
            try HostedInput.click(copy, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(pasteboard.string(forType: .string) == Self.address)
            #expect(counter.bodyRuns == ["IconHoverButtonStyle.Hovering": 2])
        }
    }

    @Test(
        "the Copy button has an accessible name before the pointer is over it"
    )
    func copyButtonHasAnAccessibleNameBeforeHover() async throws {
        let pasteboard = NSPasteboard.withUniqueName()
        defer { pasteboard.releaseGlobally() }
        let counter = ViewWorkCounter()
        try await hosting(
            HoverCopyText(text: Self.address) {
                Pasteboard.copy($0, to: pasteboard)
            },
            counter: counter
        ) { window, host in
            let copy = try #require(
                AccessibilityTree.elements(
                    of: window,
                    roles: [NSAccessibility.Role.button.rawValue],
                    subject: "copy text"
                )
                .first
            )
            #expect(
                try node(named: "Copy", in: window).role
                    == NSAccessibility.Role.button.rawValue
            )

            counter.startInteraction()
            #expect(
                AXUIElementPerformAction(copy, kAXPressAction as CFString)
                    == .success
            )
            try await SnapshotTestSupport.settle(host)

            #expect(pasteboard.string(forType: .string) == Self.address)
            #expect(counter.bodyRuns == [:])
        }
    }

    @Test("copying a selected file name that is cut gives the whole name")
    func copySelectionPreservesTheFullFileName() async throws {
        let name =
            "01 Example Track… From the original import folder disc 2.flac"
        let pasteboard = NSPasteboard.withUniqueName()
        defer { pasteboard.releaseGlobally() }
        let counter = ViewWorkCounter()
        try await hosting(
            MacImportFolderLine(
                tab: nil,
                folderName: name,
                folderPaths: [],
                onNavigateToPlacement: {}
            ),
            counter: counter
        ) { window, host in
            let text = try node(named: name, in: window)
            // The line is narrower than its name, which is therefore cut.
            let whole = (name as NSString)
                .size(withAttributes: [
                    .font: ThemeText.heading.nsFont
                ])
            #expect(text.width < whole.width)
            counter.startInteraction()
            try HostedInput.click(text, in: window)
            try await SnapshotTestSupport.settle(host)
            try HostedInput.selectAll(in: window)
            // What Copy writes of the selection, to a pasteboard of the
            // test's own.
            let selection = try #require(
                window.firstResponder as? any NSServicesMenuRequestor
            )
            #expect(
                selection.writeSelection?(to: pasteboard, types: [.string])
                    == true
            )

            #expect(pasteboard.string(forType: .string) == name)
            try await SnapshotTestSupport.settle(host)
            #expect(counter.bodyRuns == [:])
        }
    }

    private func hosting(
        _ view: some View,
        counter: ViewWorkCounter = ViewWorkCounter(),
        _ body: (NSWindow, NSView) async throws -> Void
    ) async throws {
        try await SnapshotTestSupport.withHostedWindow(
            view.environment(BugReports.recording())
                .environment(\.viewWorkCounter, counter)
                .frame(width: Self.size.width, height: Self.size.height),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try await body(window, host)
        }
    }

    private func node(named name: String, in window: NSWindow) throws
        -> AccessibilityTree.Node
    {
        let tree = try AccessibilityTree.read(of: window, subject: "copy text")
        return try #require(
            tree.nodes.first {
                if case .text(name) = $0.value { return true }
                return $0.names.contains(name)
            },
            "\(tree.nodes)"
        )
    }

    private func hover(
        _ node: AccessibilityTree.Node,
        in window: NSWindow,
        host: NSView
    ) throws {
        try HostedInput.hover(
            at: HostedInput.point(of: node, in: window, xOffset: 0),
            in: host,
            of: window
        )
    }
}
