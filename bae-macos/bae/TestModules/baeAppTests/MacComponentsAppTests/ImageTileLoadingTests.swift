import AppKit
import BaeKit
import BaeKitServices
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

    private func withStrip(
        of items: [LightboxItem],
        _ images: ImageStore,
        reduceMotion: Bool = false,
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
            .environment(\._accessibilityReduceMotion, reduceMotion),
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
