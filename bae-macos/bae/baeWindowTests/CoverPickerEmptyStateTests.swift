import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// What the gallery says of the lookup of the catalogs' pictures. A lookup
/// still out spins; one that failed shows its notice, and a release no catalog
/// links shows the block that says so.
@MainActor
struct CoverPickerEmptyStateTests {
    /// The stack the test's window presents its layers on.
    let modals = ModalWindows()

    /// The saving line's spinner is laid out in every state, hidden while
    /// nothing saves, so a lookup still out is the one more.
    @Test("Only a lookup still out spins")
    func lookupSpinsWhileOut() async throws {
        let resting = try await spinners()
        let unlinked = GalleryContent(
            groups: [],
            catalogLinked: false,
            isWaiting: false,
            showsStrip: false,
            shown: nil
        )
        #expect(try await spinners(content: unlinked) == resting)
        #expect(
            try await spinners(
                lookupFailure: DisplayError(line: "Artwork lookup failed")
            ) == resting
        )
        #expect(try await spinners(isLookingUp: true) == resting + 1)
    }

    /// A catalog whose list this device has not stored spins in its own
    /// section, so the lookup adds no spinner of its own beside it.
    @Test("A waiting catalog spins once, in the status line")
    func waitingSectionSpins() async throws {
        let resting = try await spinners()
        let waiting = GalleryContent(
            groups: [
                GallerySection(
                    title: "Discogs",
                    items: [],
                    count: 0,
                    waiting: true
                )
            ],
            catalogLinked: true,
            isWaiting: true,
            showsStrip: true,
            shown: nil
        )
        #expect(
            try await spinners(content: waiting, isLookingUp: true)
                == resting + 1
        )
    }

    private func spinners(
        content: GalleryContent = .empty,
        isLookingUp: Bool = false,
        lookupFailure: DisplayError? = nil
    ) async throws -> Int {
        let size = NSSize(width: 960, height: 700)
        return try await SnapshotTestSupport.withHostedWindow(
            MacCoverGallery(
                content: content,
                onFocus: { _ in },
                selectedCover: nil,
                lightboxLoad: LightboxImageLoad(),
                isLookingUp: isLookingUp,
                lookupFailure: lookupFailure,
                onRetry: {},
                onFindRelease: {},
                onSelect: { _ in },
                onDone: {}
            )
            .lightboxLayerEnvironment(ImageStore.stub())
            .modalWindows(modals)
            .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            return SnapshotTestSupport.descendants(of: host)
                .filter { $0 is NSProgressIndicator }
                .count
        }
    }
}
