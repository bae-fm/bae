import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A tile whose image is still loading is a plain tile, without a spinner,
/// which pulses in the lightbox's strip.
@MainActor
@Suite("Image tile loading")
struct ImageTileLoadingTests {
    @Test("a loading image draws no spinner")
    func loadingDrawsNoSpinner() async throws {
        // Bytes that never arrive keep the tile on its load.
        let images = ImageStore(fetchRemoteImage: { _, _ in
            try await Task.neverAnswers()
        })
        let side: CGFloat = 120
        let size = NSSize(width: side, height: side)
        try await SnapshotTestSupport.withHostedWindow(
            Artwork(
                content: .remote(
                    BridgeRemoteImageSet(
                        url: "https://images.example/front-original.png",
                        downscaled: []
                    )
                ),
                pointSize: side,
                cornerRadius: nil
            )
            .frame(width: side, height: side)
            .environment(images),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let spinners = SnapshotTestSupport.descendants(of: host)
                .filter { $0 is NSProgressIndicator }
            #expect(spinners.isEmpty, "drew \(spinners)")
        }
    }

    @Test(
        "a downloading thumbnail of the lightbox's strip pulses until its fetch answers"
    )
    func downloadingThumbnailPulses() async throws {
        let gate = FetchGate()
        // Once the gate opens, the catalog serves no picture.
        let images = ImageStore(fetchRemoteImage: { _, _ in
            await gate.pass()
            return nil
        })
        let items = [remoteItem("front"), remoteItem("back")]
        try await withStrip(of: items, images) { host in
            try await Wait.untilLaidOut(host) {
                pulses(under: host) == items.count
            }
            await gate.open()
            try await Wait.untilLaidOut(host) { pulses(under: host) == 0 }
        }
    }

    @Test("a downloading thumbnail rests while motion is reduced")
    func downloadingThumbnailRestsWithReducedMotion() async throws {
        let images = ImageStore(fetchRemoteImage: { _, _ in
            try await Task.neverAnswers()
        })
        let items = [remoteItem("front"), remoteItem("back")]
        try await withStrip(of: items, images, reduceMotion: true) { host in
            try await SnapshotTestSupport.settle(host)
            #expect(pulses(under: host) == 0)
        }
    }

    @Test("a downloading picture rests under a fixed clock")
    func aDownloadingPictureRestsUnderAFixedClock() async throws {
        let images = ImageStore(fetchRemoteImage: { _, _ in
            try await Task.neverAnswers()
        })
        let items = [remoteItem("front"), remoteItem("back")]
        try await withStrip(
            of: items,
            images,
            clockNow: Date(timeIntervalSinceReferenceDate: 0)
        ) { host in
            try await Wait.untilLaidOut(host) {
                tiles(under: host) == items.count
            }
            try await SnapshotTestSupport.settle(host)
            #expect(pulses(under: host) == 0)
        }
    }

    @Test("a cover stays until its new scale arrives")
    func aCoverStaysUntilItsNewScaleArrives() async throws {
        let picture = try solidPicture(red: 1, blue: 0)
        let gate = FetchGate()
        let asked = Recorded([UInt32]())
        let images = ImageStore(fetchLibraryImageBytes: { _, slot in
            asked.change { $0.append(slot.pixels) }
            // The picture of a screen of twice the scale waits at the gate.
            if slot.pixels == 240 {
                await gate.pass()
            }
            return picture
        })
        try await SnapshotTestSupport.withHostedWindow(
            cover("kept", images, scale: 1),
            size: Self.coverSize
        ) { _, host in
            try await Wait.until {
                asked.value == [120] && images.unansweredImages == 0
            }
            try await SnapshotTestSupport.settle(host)

            host.rootView.content = cover("kept", images, scale: 2)
            try await Wait.untilLaidOut(host) { asked.value == [120, 240] }
            try await SnapshotTestSupport.settle(host)
            #expect(try colour(of: host).redComponent > 0.8)

            await gate.open()
            try await Wait.until { images.unansweredImages == 0 }
            try await SnapshotTestSupport.settle(host)
            #expect(try colour(of: host).redComponent > 0.8)
        }
    }

    @Test("a recycled cover drops the old answer")
    func recycledCoverDropsTheOldAnswer() async throws {
        let old = try solidPicture(red: 1, blue: 0)
        let new = try solidPicture(red: 0, blue: 1)
        let gate = FetchGate()
        let asked = Counter()
        let images = ImageStore(fetchLibraryImageBytes: { ref, _ in
            asked.increment()
            guard ref.id == "old" else { return new }
            await gate.pass()
            return old
        })
        let counter = ViewWorkCounter()
        try await SnapshotTestSupport.withHostedWindow(
            cover("old", images, scale: 1)
                .environment(\.viewWorkCounter, counter),
            size: Self.coverSize
        ) { _, host in
            try await Wait.until { asked.count == 1 }

            host.rootView.content = cover("new", images, scale: 1)
                .environment(\.viewWorkCounter, counter)
            // The old cover's fetch is still at the gate.
            try await Wait.until {
                asked.count == 2 && images.unansweredImages == 1
            }
            try await SnapshotTestSupport.settle(host)
            #expect(try colour(of: host).blueComponent > 0.8)

            counter.startInteraction()
            await gate.open()
            try await Wait.until { images.unansweredImages == 0 }
            try await SnapshotTestSupport.settle(host)
            #expect(try colour(of: host).blueComponent > 0.8)
            #expect(counter.work(of: "ArtworkPicture") == nil)
            #expect(
                images.cachedImage(
                    .libraryImage(imageRef("old")),
                    slot: ImageSlot(
                        pointSize: 120,
                        fit: .cover,
                        displayScale: 1
                    )
                ) == nil
            )
        }
    }

    private static let coverSize = NSSize(width: 120, height: 120)

    /// The cover `id` on a screen of `scale` pixels a point.
    private func cover(_ id: String, _ images: ImageStore, scale: CGFloat)
        -> some View
    {
        Artwork(
            content: .libraryImage(imageRef(id)),
            pointSize: Self.coverSize.width,
            cornerRadius: nil
        )
        .environment(\.displayScale, scale)
        .environment(images)
    }

    private func imageRef(_ id: String) -> BridgeImageRef {
        BridgeImageRef(id: id, version: "1", imageType: .cover)
    }

    private func solidPicture(red: CGFloat, blue: CGFloat) throws -> Data {
        try PngFixture.bytes(
            width: 240,
            height: 240,
            color: CGColor(srgbRed: red, green: 0, blue: blue, alpha: 1)
        )
    }

    /// The colour `host` draws at its middle.
    private func colour(of host: NSView) throws -> NSColor {
        try SnapshotTestSupport.colour(
            in: SnapshotTestSupport.bitmap(of: host),
            across: 0.5
        )
    }

    /// How many pulsing tiles are under `view`, pulsing or at rest.
    private func tiles(under view: NSView) -> Int {
        SnapshotTestSupport.descendants(of: view)
            .filter { $0 is PulsingTileNSView }
            .count
    }

    private func withStrip(
        of items: [LightboxItem],
        _ images: ImageStore,
        reduceMotion: Bool = false,
        clockNow: Date? = nil,
        _ body: (NSView) async throws -> Void
    ) async throws {
        let size = NSSize(width: 600, height: 500)
        try await SnapshotTestSupport.withHostedWindow(
            MacLightbox(
                place: LightboxPlace(
                    items: items,
                    current: items[0],
                    neighbors: LightboxNeighbors(
                        previous: items[1].id,
                        next: items[1].id
                    )
                ),
                load: LightboxImageLoad(),
                onSelect: { _ in },
                onDismiss: {}
            )
            .frame(width: size.width, height: size.height)
            .environment(images)
            .environment(BugReports.recording())
            .environment(\._accessibilityReduceMotion, reduceMotion)
            .environment(\.clockNow, clockNow),
            size: size
        ) { _, host in
            try await body(host)
        }
    }

    /// How many layers under `view` pulse.
    private func pulses(under view: NSView) -> Int {
        func count(_ layer: CALayer) -> Int {
            (layer.animationKeys()?.contains("pulse") == true ? 1 : 0)
                + (layer.sublayers ?? []).map(count).reduce(0, +)
        }
        return view.layer.map(count) ?? 0
    }

    private func remoteItem(_ name: String) -> LightboxItem {
        LightboxItem(
            id: name,
            label: name,
            image: .remote(
                BridgeRemoteImageSet(
                    url: "https://images.example/\(name).png",
                    downscaled: []
                )
            )
        )
    }
}
