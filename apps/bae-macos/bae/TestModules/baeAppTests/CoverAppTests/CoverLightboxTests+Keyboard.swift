import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGalleryTestSupport
@testable import baeTestSupport

extension CoverLightboxTests {
    /// The controls only the gallery has: the lightbox has none of them.
    static let galleryOnly: Set<String> = [
        "Use as cover", "Done", "View in lightbox",
        "Previous image", "Next image",
    ]

    /// The names of the elements in `window` that `kept` accepts, as the
    /// accessibility tree names them.
    func names(
        in window: NSWindow,
        where kept: (AccessibilityTree.Node) -> Bool
    ) throws -> Set<String> {
        let tree = try AccessibilityTree.read(
            of: window,
            subject: "the cover gallery"
        )
        return Set(
            tree.nodes.filter(kept).compactMap(\.controlName)
        )
    }

    /// The names of the elements in `window` that `galleryOnly` lists.
    func galleryControls(in window: NSWindow) throws -> Set<String> {
        try names(in: window) {
            $0.controlName.map(Self.galleryOnly.contains) ?? false
        }
    }

    /// Hosts the gallery with two remote covers and the fixture's files, laid
    /// out in `direction`, its images read, and runs `body` on its window.
    func withGallery(
        _ gallery: CoverGalleryFixture,
        direction: LayoutDirection = .leftToRight,
        _ body: (NSWindow, NSView) async throws -> Void
    ) async throws {
        defer { answers.close() }
        let images = CoverGalleryFixture.imageStore(line: answers)
        let size = NSSize(width: 960, height: 700)
        try await SnapshotTestSupport.withHostedWindow(
            gallery
                .lightboxLayerEnvironment(images)
                .modalWindows(modals)
                .frame(width: size.width, height: size.height)
                .environment(\.layoutDirection, direction),
            size: size,
            fake: answers,
            body
        )
    }

    @Test(
        "Left shows the next cover from right to left",
        AppHost.foreground
    )
    func leftShowsTheNextCoverFromRightToLeft() async throws {
        var selected: BridgeCoverSelection?
        let scan = releaseFile(CoverGalleryFixture.localFile)
        let gallery = CoverGalleryFixture(
            files: [scan],
            onSelect: { selected = $0 }
        )
        // Front is shown, Booklet is after it and the file is before it.
        try await withGallery(gallery, direction: .rightToLeft) {
            window,
            host in
            try HostedInput.keyDown(.leftArrow, in: window)
            try await Wait.untilSettled(window: window, fake: answers)
            try HostedInput.keyEquivalent(.return, in: host)
            try await Wait.untilSettled(window: window, fake: answers)
            #expect(selected == CoverGalleryFixture.booklet.selection)
        }
    }

    /// What has the keyboard focus after each of `steps` presses of Tab:
    /// each element's role and name, `unnamed` for an element with none.
    func tabWalk(
        in window: NSWindow,
        host: NSView,
        steps: Int
    ) async throws -> [[String]] {
        var walk: [[String]] = []
        for _ in 0..<steps {
            HostedInput.selectNextKey(in: window)
            try await SnapshotTestSupport.settle(host)
            walk.append(
                try AccessibilityTree.focusedControls(
                    in: window,
                    subject: "the cover gallery"
                )
            )
        }
        return walk
    }

    @Test(
        "With the lightbox closed, Tab stops only at named controls",
        AppHost.foreground
    )
    func closedTabStopsAreNamed() async throws {
        try await withGallery(CoverGalleryFixture()) { window, host in
            let walk = try await SnapshotTestSupport.withKeyboardNavigation(
                in: window
            ) {
                try await tabWalk(in: window, host: host, steps: 24)
            }
            // Every stop is a named button, and Tab goes round the gallery's
            // controls, each once in a loop. The preview's picture is one
            // stop.
            #expect(
                walk.allSatisfy { stop in
                    stop.count == 1 && stop[0].hasPrefix("AXButton ")
                        && stop[0] != "AXButton unnamed"
                },
                "\(walk)"
            )
            let stops = walk.flatMap { $0 }
            let loop = Set(stops).count
            #expect(
                zip(stops, stops.dropFirst(loop)).allSatisfy(==),
                "\(stops)"
            )
            #expect(
                Set(stops)
                    .isSuperset(of: [
                        "AXButton Previous image", "AXButton Next image",
                        "AXButton Done", "AXButton View in lightbox",
                    ]),
                "\(stops)"
            )
        }
    }

    @Test(
        "The preview's picture wears the ring only with Keyboard navigation on",
        AppHost.foreground
    )
    func previewPictureWearsTheRing() async throws {
        try await withGallery(CoverGalleryFixture()) { window, host in
            let picture = try #require(
                AccessibilityTree.read(of: window, subject: "the preview")
                    .nodes.first { $0.controlName == "View in lightbox" }
            )
            .frame
            // The colour just outside the picture, where its ring draws.
            @MainActor
            func beside() throws -> NSColor {
                try SnapshotTestSupport.colour(
                    in: SnapshotTestSupport.bitmap(of: host),
                    at: NSPoint(x: picture.minX - 1.5, y: picture.midY),
                    of: host
                )
            }
            // The gallery gave the preview the keyboard as it opened.
            let opened = try beside()

            try await SnapshotTestSupport.withKeyboardNavigation(in: window) {
                try await SnapshotTestSupport.settle(host)
                #expect(try beside() != opened)
            }
        }
    }

    @Test(
        "With the lightbox open, the keyboard and VoiceOver reach only the lightbox",
        AppHost.foreground
    )
    func lightboxTakesTheKeyboard() async throws {
        let gallery = CoverGalleryFixture()
        try await withGallery(gallery) { window, host in
            // Closed, the gallery's controls are in the tree.
            #expect(
                try galleryControls(in: window)
                    .isSuperset(of: ["Use as cover", "Done"])
            )
            try open(.space, window: window, host: host)
            let panel = try await LayerPanels.top(modals)
            try await show(
                CoverGalleryFixture.front,
                with: gallery.lightbox,
                in: window
            )
            let layer = try LayerPanels.content(of: panel)
            #expect(autoreleasepool { panel.isAccessibilityModal() })
            // Open, VoiceOver reads none of the gallery's controls.
            #expect(try galleryControls(in: panel).isEmpty)
            // Tab goes round the lightbox's own controls and never to one
            // of the gallery's, and never to nothing the tree lists.
            let walk = try await tabWalk(in: panel, host: layer, steps: 16)
            for focused in walk {
                #expect(!focused.isEmpty)
                #expect(
                    focused.allSatisfy { stop in
                        !Self.galleryOnly.contains { stop.hasSuffix($0) }
                    }
                )
            }
        }
    }
}
