import AppKit
import BaeKit
import BaeKitServices
import Observation
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A cover picker wraps `Artwork` in a `Button` and derives the whole tap
/// region from the image (see `MacAlbumChangeCover.remoteCoverOption`); the album
/// grid card does the same with `.onTapGesture`. If `Artwork` renders no
/// hittable pixels, a click at the cover's center falls through and the button
/// never fires. This drives a synthesized click into the real `Artwork`
/// inside that wrapper and asserts the button's action ran.
///
/// `NSHostingView.hitTest` is not load-bearing here: SwiftUI renders the whole
/// Button + Artwork tree into the single hosting view with no descendant
/// `NSView`, so it returns the hosting view itself whether or not the content
/// is hittable. Sending a real mouse event through the window exercises
/// SwiftUI's own hit-testing, which is where `.contentShape` takes effect.
@Suite("Artwork hit testing")
struct ArtworkHitTestingTests {
    @MainActor
    @Test("a click at the cover center fires the wrapping button")
    func coverCenterClickFiresButton() async throws {
        let side: CGFloat = 120
        let tapBox = TapBox()
        let size = NSSize(width: side, height: side)
        try await AppHostedWindow.with(
            Button(action: { tapBox.tapped = true }) {
                Artwork(imageRef: nil, pointSize: side, cornerRadius: nil)
                    .frame(width: side, height: side)
            }
            .buttonStyle(.plain)
            .environment(\.colorScheme, .dark),
            in: .stores,
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)

            let bounds = NSRect(origin: .zero, size: size)
            let center = NSPoint(x: bounds.midX, y: bounds.midY)

            try HostedInput.click(at: center, in: window)
            try await Wait.until { tapBox.tapped }
        }
    }
}

/// A cover whose load failed — an archive answering 503 — offers another try
/// on the slot itself: clicking the failed placeholder asks the store again,
/// and the art the second answer carries is what the slot then shows.
@Suite("Artwork retry")
struct ArtworkRetryTests {
    @MainActor
    @Test("clicking a failed cover asks for it again")
    func clickingAFailedCoverAsksAgain() async throws {
        let side: CGFloat = 120
        let size = NSSize(width: side, height: side)
        let attempts = Counter()
        let bytes = try solidPNG()
        let store = ImageStore(fetchRemoteImage: { _, _ in
            let attempt = attempts.increment()
            if attempt == 1 {
                throw URLError(.badServerResponse)
            }
            return bytes
        })
        let content = ImageContent.remote(
            BridgeRemoteImageSet(
                url: "https://images.example/front.jpg",
                downscaled: []
            )
        )
        // The cache drops its images while the Mac is short of memory, so the
        // test counts the images stored and reads none back.
        let stored = Counter()
        let observer = NotificationCenter.default.addObserver(
            forName: ImageStore.didStoreImage,
            object: nil,
            queue: nil
        ) { _ in stored.increment() }
        defer { NotificationCenter.default.removeObserver(observer) }
        try await SnapshotTestSupport.withHostedWindow(
            Artwork(content: content, pointSize: side, cornerRadius: nil)
                .frame(width: side, height: side)
                .environment(store),
            size: size
        ) { window, host in
            try await Wait.until { attempts.count == 1 }
            try await SnapshotTestSupport.settle(host)

            // The failed tile is drawn once the load's error has reached the
            // main actor, a turn after the store was asked; a click before
            // that lands on the plain tile and asks for nothing. The tree
            // has no AppKit view or accessibility element to wait on, so
            // click at each idle of the run loop until the store is asked.
            let end = ContinuousClock.now.advanced(by: HangGuard.duration)
            while attempts.count < 2 {
                try HostedInput.click(
                    at: NSPoint(x: side / 2, y: side / 2),
                    in: window
                )
                try await Wait.nextIdle(
                    before: end,
                    file: #filePath,
                    line: #line
                )
            }
            try await Wait.until {
                stored.count > 0 && store.unansweredImages == 0
            }
        }
    }

    private func solidPNG() throws -> Data {
        let bitmap = try #require(
            NSBitmapImageRep(
                bitmapDataPlanes: nil,
                pixelsWide: 8,
                pixelsHigh: 8,
                bitsPerSample: 8,
                samplesPerPixel: 4,
                hasAlpha: true,
                isPlanar: false,
                colorSpaceName: .deviceRGB,
                bytesPerRow: 0,
                bitsPerPixel: 0
            )
        )
        return try #require(bitmap.representation(using: .png, properties: [:]))
    }
}

@MainActor
@Observable
private final class TapBox {
    var tapped = false
}
