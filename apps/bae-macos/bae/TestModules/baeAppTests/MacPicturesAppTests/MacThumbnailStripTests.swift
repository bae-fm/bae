import AppKit
import BaeKit
import BaeKitViews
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

    /// The thumbnail named `name`; nil when the strip lists none.
    private func thumbnail(named name: String, in window: NSWindow) throws
        -> AccessibilityTree.Node?
    {
        try AccessibilityTree.read(of: window, subject: "the strip").nodes
            .first { $0.controlName == name }
    }

    /// The horizontal centre of the thumbnail named `name`, in the window's
    /// coordinates.
    private func centre(of name: String, in window: NSWindow) throws -> CGFloat?
    {
        try thumbnail(named: name, in: window)?.center(in: window).x
    }

    /// The width of the thumbnail named `name`.
    private func width(of name: String, in window: NSWindow) throws -> Double? {
        try thumbnail(named: name, in: window)?.width
    }

    /// The centre of the thumbnail named `name`, in the window's coordinates.
    private func point(of name: String, in window: NSWindow) throws -> NSPoint {
        try #require(try thumbnail(named: name, in: window)).center(in: window)
    }

    /// The colour `host` draws at `point`, in the window's coordinates.
    private func colour(at point: NSPoint, in host: NSView) throws -> NSColor {
        let middle = host.convert(point, from: nil)
        return try SnapshotTestSupport.colour(
            in: SnapshotTestSupport.bitmap(
                of: host,
                in: NSRect(
                    x: middle.x - 2,
                    y: middle.y - 2,
                    width: 4,
                    height: 4
                )
            ),
            across: 0.5
        )
    }

    /// A thumbnail as the lightbox draws it.
    private func lightboxThumbnail(_ item: LightboxItem) -> Artwork {
        Artwork(
            content: item.image,
            contentMode: .fit,
            pointSize: 2 * MacThumbnailStripLayout.thumbnailHeight,
            cornerRadius: nil,
            pulsesWhileLoading: true
        )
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

extension MacThumbnailStripTests {
    /// Spec §3.7: a click on a thumbnail shows its picture and centers it, and
    /// a click anywhere else on the strip closes the lightbox.
    @Test("A click selects a thumbnail and one beside it does not")
    func aClickSelectsAThumbnailAndOneBesideItDoesNot() async throws {
        let size = NSSize(width: 800, height: 90)
        let pick = StripPick(current: "Shown")
        let counter = ViewWorkCounter()
        let view = PickingStrip(
            pick: pick,
            groups: [
                LightboxGroup(
                    title: "Pictures",
                    items: ["One", "Two", "Shown", "Four"].map(item)
                )
            ]
        ) { _ in Color.gray.frame(width: 56) }
        .environment(\.viewWorkCounter, counter)
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            try await Wait.untilLaidOut(host) {
                try centre(of: "Shown", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)
            let first = try point(of: "One", in: window)

            counter.startInteraction()
            try HostedInput.click(
                at: NSPoint(x: 50, y: first.y),
                in: window
            )
            try await SnapshotTestSupport.settle(host)
            #expect(pick.beside == 1)
            #expect(pick.current == "Shown")
            #expect((counter.work(of: "MacThumbnailStrip")?.bodies ?? 0) == 0)

            counter.startInteraction()
            try HostedInput.click(at: first, in: window)
            try await SnapshotTestSupport.settle(host)
            #expect(pick.current == "One")
            #expect(pick.beside == 1)
            let centred = try #require(try centre(of: "One", in: window))
            #expect(abs(centred - size.width / 2) < 1)
            #expect(counter.work(of: "MacThumbnailStrip")?.bodies == 1)
        }
    }

    /// A failed thumbnail is the design system's retry tile, which takes the
    /// whole slot.
    @Test("A failed thumbnail retries and leaves the shown picture")
    func aFailedThumbnailRetries() async throws {
        let size = NSSize(width: 600, height: 90)
        let picture = try PngFixture.bytes(width: 128, height: 64)
        let square = try PngFixture.bytes(width: 64, height: 64)
        let fetches = Counter()
        let images = ImageStore(fetchLibraryImageBytes: { ref, _ in
            guard ref.id == "Retried" else { return square }
            if fetches.increment() == 1 {
                throw PictureRefused()
            }
            return picture
        })
        let pick = StripPick(current: "Shown")
        let counter = ViewWorkCounter()
        let view = PickingStrip(
            pick: pick,
            groups: [
                LightboxGroup(
                    title: "Pictures",
                    items: ["Retried", "Shown"].map(item)
                )
            ],
            content: lightboxThumbnail
        )
        .environment(\.viewWorkCounter, counter)
        .environment(images)
        .environment(BugReports.recording())
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            try await Wait.until {
                fetches.count == 1 && images.unansweredImages == 0
            }
            try await SnapshotTestSupport.settle(host)

            // A corner of the thumbnail, away from the tile's icon.
            let failed = try point(of: "Retried", in: window)
            counter.startInteraction()
            try HostedInput.click(
                at: NSPoint(x: failed.x - 24, y: failed.y - 24),
                in: window
            )
            try await Wait.untilLaidOut(host) {
                try width(of: "Retried", in: window) == 112
            }
            try await SnapshotTestSupport.settle(host)
            #expect(fetches.count == 2)
            #expect(pick.current == "Shown")
            #expect(pick.beside == 0)
            #expect((counter.work(of: "MacThumbnailStrip")?.bodies ?? 0) == 0)
            // Only the retried thumbnail draws again: for the click, for the
            // tile it shows while it asks again, and for its picture.
            #expect(counter.work(of: "Artwork")?.instances == 1)
            #expect(try counter.bodies(of: "Artwork") <= 3)
        }
    }

    /// The render server plays the glide, so the test reads the animation on
    /// the clip view's layer, with the window's layer clock held so that the
    /// layer keeps it.
    @Test("A newly shown thumbnail glides to the middle")
    func aNewlyShownThumbnailGlidesToTheMiddle() async throws {
        let size = NSSize(width: 800, height: 90)
        let pick = StripPick(current: "Shown")
        let view = PickingStrip(
            pick: pick,
            groups: [
                LightboxGroup(
                    title: "Pictures",
                    items: ["One", "Two", "Shown", "Four"].map(item)
                )
            ]
        ) { _ in Color.gray.frame(width: 56) }
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            try await Wait.untilLaidOut(host) {
                try centre(of: "Shown", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)
            let clip = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            .contentView
            // AppKit gives the clip view its layer when the window first
            // takes its views' layers, which can come after the layout.
            try await Wait.untilLaidOut(host) { clip.layer != nil }
            let layer = try #require(clip.layer)
            #expect(layer.animation(forKey: "glide") == nil)
            let before = clip.bounds.origin.x

            try await window.holdingLayerClock { _ in
                try HostedInput.click(
                    at: try point(of: "One", in: window),
                    in: window
                )
                try await Wait.untilLaidOut(host) {
                    layer.animation(forKey: "glide") != nil
                }

                let glide = try #require(
                    layer.animation(forKey: "glide") as? CABasicAnimation
                )
                #expect(glide.keyPath == "bounds.origin")
                #expect(glide.duration == 0.2)
                #expect(glide.isAdditive)
                // The clip view is at its new place, and the layer plays the
                // way there from the old one.
                let from = try #require(glide.fromValue as? NSValue)
                #expect(clip.bounds.origin.x != before)
                #expect(from.pointValue.x == before - clip.bounds.origin.x)
                #expect((glide.toValue as? NSValue)?.pointValue == .zero)
            }
        }
    }

    /// Spec §3.7: the person scrolls the strip without changing the shown
    /// picture, and a resize puts its thumbnail back at the centre.
    @Test(
        "A wheel scrolls the strip and a resize puts the shown thumbnail back"
    )
    func aWheelScrollsTheStripAndAResizePutsTheShownThumbnailBack()
        async throws
    {
        let size = NSSize(width: 800, height: 90)
        let pick = StripPick(current: "Shown")
        let counter = ViewWorkCounter()
        let view = PickingStrip(
            pick: pick,
            groups: [
                LightboxGroup(
                    title: "Pictures",
                    items: ["One", "Two", "Shown", "Four"].map(item)
                )
            ]
        ) { _ in Color.gray.frame(width: 56) }
        .environment(\.viewWorkCounter, counter)
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            try await Wait.untilLaidOut(host) {
                try centre(of: "Shown", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)

            let strip = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )

            counter.startInteraction()
            try await strip.gesture(sidewaysBy: -50) {
                try await Wait.untilLaidOut(host) {
                    try centre(of: "Shown", in: window) != size.width / 2
                }
            }
            try await SnapshotTestSupport.settle(host)
            let scrolled = try #require(try centre(of: "Shown", in: window))
            #expect(abs(scrolled - (size.width / 2 - 50)) < 1)
            #expect(pick.current == "Shown")
            #expect((counter.work(of: "MacThumbnailStrip")?.bodies ?? 0) == 0)

            counter.startInteraction()
            try await HostedResize.narrow(window, steps: 1, stride: 300)
            try await SnapshotTestSupport.settle(host)
            let centred = try #require(try centre(of: "Shown", in: window))
            #expect(abs(centred - window.frame.width / 2) < 1)
            #expect((counter.work(of: "MacThumbnailStrip")?.bodies ?? 0) == 0)
        }
    }

    @Test("The first thumbnail is at the right in Hebrew")
    func theFirstThumbnailIsAtTheRightInHebrew() async throws {
        let size = NSSize(width: 800, height: 90)
        let view = MacThumbnailStrip(
            groups: [
                LightboxGroup(
                    title: "Earlier",
                    items: ["One", "Two"].map(item)
                ),
                LightboxGroup(
                    title: "Later",
                    items: ["Shown", "Four"].map(item)
                ),
            ],
            current: "Shown",
            onSelect: { _ in },
            onClickBeside: {}
        ) { _ in Color.gray.frame(width: 56) }
        .environment(\.layoutDirection, .rightToLeft)
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            try await Wait.untilLaidOut(host) {
                try centre(of: "Shown", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)
            let centres = try ["One", "Two", "Shown", "Four"]
                .map { name in
                    try #require(try centre(of: name, in: window))
                }
            #expect(centres == centres.sorted(by: >), "\(centres)")
            #expect(abs(centres[2] - size.width / 2) < 1)
        }
    }

    @Test("Thumbnails stay until their new scale arrives")
    func thumbnailsStayUntilTheirNewScaleArrives() async throws {
        let size = NSSize(width: 600, height: 90)
        let square = try PngFixture.bytes(
            width: 224,
            height: 224,
            color: CGColor(srgbRed: 1, green: 0, blue: 0, alpha: 1)
        )
        let spread = try PngFixture.bytes(
            width: 448,
            height: 224,
            color: CGColor(srgbRed: 0, green: 0, blue: 1, alpha: 1)
        )
        let gate = FetchGate()
        let asked = Counter()
        let images = ImageStore(fetchLibraryImageBytes: { ref, slot in
            asked.increment()
            // The pictures of a screen of twice the scale wait at the gate.
            if slot.pixels == 224 {
                await gate.pass()
            }
            return ref.id == "Spread" ? spread : square
        })
        func view(scale: CGFloat) -> some View {
            MacThumbnailStrip(
                groups: [
                    LightboxGroup(
                        title: "Pictures",
                        items: ["Shown", "Spread"].map(item)
                    )
                ],
                current: "Shown",
                onSelect: { _ in },
                onClickBeside: {},
                content: lightboxThumbnail
            )
            .environment(\.displayScale, scale)
            .environment(images)
        }
        try await SnapshotTestSupport.withHostedWindow(
            view(scale: 1),
            size: size
        ) { window, host in
            try await Wait.until {
                asked.count == 2 && images.unansweredImages == 0
            }
            try await SnapshotTestSupport.settle(host)

            host.rootView.content = view(scale: 2)
            try await Wait.untilLaidOut(host) { asked.count == 4 }
            try await SnapshotTestSupport.settle(host)

            #expect(try width(of: "Shown", in: window) == 56)
            #expect(try width(of: "Spread", in: window) == 112)
            #expect(
                try colour(at: try point(of: "Shown", in: window), in: host)
                    .redComponent > 0.8
            )
            #expect(
                try colour(at: try point(of: "Spread", in: window), in: host)
                    .blueComponent > 0.8
            )
            await gate.open()
            try await Wait.until { images.unansweredImages == 0 }
        }
    }
}

/// The strip's caller: the picture shown now, and the clicks beside the
/// thumbnails.
@MainActor
@Observable
private final class StripPick {
    var current: String
    var beside = 0

    init(current: String) {
        self.current = current
    }

    func clickBeside() {
        beside += 1
    }
}

private struct PickingStrip<Content: View>: View {
    let pick: StripPick
    let groups: [LightboxGroup<LightboxItem>]
    @ViewBuilder
    let content: (LightboxItem) -> Content

    var body: some View {
        MacThumbnailStrip(
            groups: groups,
            current: pick.current,
            onSelect: { pick.current = $0 },
            onClickBeside: { pick.clickBeside() },
            content: content
        )
    }
}

private struct PictureRefused: Error {}
