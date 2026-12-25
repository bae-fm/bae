import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import BaeKitServices
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The strip keeps the shown picture's thumbnail at its centre (spec §3.7),
/// also while a source before it grows.
@MainActor
struct MacThumbnailStripTests {
    @Test(
        "The shown thumbnail stays at the centre while an earlier source loads"
    )
    func holdsStillWhileAnEarlierSourceLoads() async throws {
        let size = NSSize(width: 600, height: 90)
        let shown = item("Shown")
        let later = [item("Later one"), shown, item("Later two")]
        func view(earlier: [LightboxItem], waiting: Bool) -> some View {
            MacThumbnailStrip(
                groups: [
                    LightboxGroup(
                        title: "Earlier",
                        items: earlier,
                        waiting: waiting
                    ),
                    LightboxGroup(title: "Later", items: later),
                ],
                current: shown.id,
                onSelect: { _ in },
                onClickBeside: {}
            ) { _ in
                Color.gray.frame(width: 80)
            }
            .frame(width: size.width, height: size.height)
        }
        try await SnapshotTestSupport.withHostedWindow(
            view(earlier: [], waiting: true),
            size: size
        ) { window, host in
            try await Wait.untilLaidOut(host) {
                try centre(of: "Shown", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)
            let before = try #require(try centre(of: "Shown", in: window))
            #expect(abs(before - size.width / 2) < 1)
            host.rootView.content = view(
                earlier: [item("Early one"), item("Early two")],
                waiting: false
            )
            try await Wait.untilLaidOut(host) {
                try centre(of: "Early one", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)
            let after = try #require(try centre(of: "Shown", in: window))
            #expect(abs(after - size.width / 2) < 1)
        }
    }

    /// A thumbnail is as wide as its picture's shape, which the strip learns
    /// when the picture arrives, so one before the shown one widens in place.
    @Test(
        "The shown thumbnail stays at the centre while an earlier one widens"
    )
    func holdsStillWhileAnEarlierThumbnailWidens() async throws {
        try await expectShownCentred(
            whileWidening: "Early",
            of: ["Early", "Shown"],
            under: "Pictures"
        )
    }

    /// A source is as wide as the wider of its name and its thumbnails, so
    /// under a longer name a thumbnail widens and its source does not.
    @Test(
        "The shown thumbnail stays at the centre while it widens under a longer title"
    )
    func holdsStillWhileAThumbnailWidensUnderALongerTitle() async throws {
        try await expectShownCentred(
            whileWidening: "Shown",
            of: ["Shown"],
            under: "A catalog with a very long name"
        )
    }

    /// Shows one source of the thumbnails named `names` under `title`, widens
    /// the one named `widening` from 56 to 112 points, and expects the one
    /// named "Shown" at the strip's centre before and after.
    private func expectShownCentred(
        whileWidening widening: String,
        of names: [String],
        under title: String
    ) async throws {
        let size = NSSize(width: 600, height: 90)
        let items = names.map(item)
        func view(wideningWidth: CGFloat) -> some View {
            MacThumbnailStrip(
                groups: [LightboxGroup(title: title, items: items)],
                current: "Shown",
                onSelect: { _ in },
                onClickBeside: {}
            ) { item in
                Color.gray.frame(
                    width: item.id == widening ? wideningWidth : 80
                )
            }
            .frame(width: size.width, height: size.height)
        }
        try await SnapshotTestSupport.withHostedWindow(
            view(wideningWidth: 56),
            size: size
        ) { window, host in
            try await Wait.untilLaidOut(host) {
                try centre(of: "Shown", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)
            let before = try #require(try centre(of: "Shown", in: window))
            #expect(abs(before - size.width / 2) < 1)
            host.rootView.content = view(wideningWidth: 112)
            try await Wait.untilLaidOut(host) {
                try width(of: widening, in: window) == 112
            }
            try await SnapshotTestSupport.settle(host)
            let after = try #require(try centre(of: "Shown", in: window))
            #expect(abs(after - size.width / 2) < 1)
        }
    }

    /// Spec §3.7: each thumbnail keeps its picture's shape and is
    /// `size-thumbnail` tall.
    @Test("Each thumbnail keeps its picture's shape")
    func thumbnailsKeepTheirPicturesShapes() async throws {
        let size = NSSize(width: 600, height: 90)
        let square = item("Square")
        let spread = item("Spread")
        let squarePNG = try PngFixture.bytes(width: 64, height: 64)
        let spreadPNG = try PngFixture.bytes(width: 128, height: 64)
        let fetches = Counter()
        let images = ImageStore(fetchLibraryImageBytes: { ref, _ in
            fetches.increment()
            return ref.id == "Spread" ? spreadPNG : squarePNG
        })
        let height = MacThumbnailStripLayout.thumbnailHeight
        let view = MacThumbnailStrip(
            groups: [
                LightboxGroup(title: "Pictures", items: [square, spread])
            ],
            current: square.id,
            onSelect: { _ in },
            onClickBeside: {}
        ) { item in
            Artwork(
                content: item.image,
                contentMode: .fit,
                pointSize: 2 * height,
                cornerRadius: nil
            )
        }
        .environment(images)
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            try await Wait.until {
                fetches.count == 2 && images.unansweredImages == 0
            }
            try await SnapshotTestSupport.settle(host)
            let squareWidth = try width(of: "Square", in: window)
            let spreadWidth = try width(of: "Spread", in: window)
            #expect(squareWidth == Double(height))
            #expect(spreadWidth == Double(2 * height))
        }
    }

    /// The person drags the window's edge while the strip shows. The scroll
    /// view sizes the strip's room at its ends, so no step of the drag builds
    /// a thumbnail again, and the shown thumbnail stays at the centre.
    @Test("Resizing the window builds no thumbnail again")
    func resizeBuildsNoThumbnail() async throws {
        let size = NSSize(width: 800, height: 90)
        let shown = item("Shown")
        let builds = WorkCount()
        let view = MacThumbnailStrip(
            groups: [
                LightboxGroup(
                    title: "Pictures",
                    items: [item("One"), item("Two"), shown, item("Four")]
                )
            ],
            current: shown.id,
            onSelect: { _ in },
            onClickBeside: {},
            content: { _ in builds.counting(Color.gray.frame(width: 80)) }
        )
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            try await Wait.untilLaidOut(host) {
                try centre(of: "Shown", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)
            let before = builds.value
            try await HostedResize.narrow(window, steps: 1, stride: 300)
            #expect(window.frame.width < size.width)
            #expect(
                builds.value == before,
                "the strip built \(builds.value - before) thumbnails during the resize"
            )
            let centred = try #require(try centre(of: "Shown", in: window))
            #expect(abs(centred - window.frame.width / 2) < 1)
        }
    }

    /// The horizontal centre of the thumbnail named `name`, in the window's
    /// coordinates.
    private func centre(of name: String, in window: NSWindow) throws -> CGFloat?
    {
        try AccessibilityTree.read(of: window, subject: "the strip").nodes
            .first { $0.controlName == name }
            .map { $0.center(in: window).x }
    }

    /// The width of the thumbnail named `name`.
    private func width(of name: String, in window: NSWindow) throws -> Double? {
        try AccessibilityTree.read(of: window, subject: "the strip").nodes
            .first { $0.controlName == name }
            .map(\.width)
    }

    private func item(_ name: String) -> LightboxItem {
        LightboxItem(
            id: name,
            label: name,
            image: .libraryImage(
                BridgeImageRef(id: name, version: "v1", imageType: .cover)
            )
        )
    }
}
