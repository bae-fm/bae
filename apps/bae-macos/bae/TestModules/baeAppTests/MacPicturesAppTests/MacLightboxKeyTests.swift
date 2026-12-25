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

/// The lightbox's Left and Right keys go to the picture that the arrow on
/// their side goes to.
@MainActor
@Suite("Lightbox keys")
struct MacLightboxKeyTests {
    @Test("Left goes to the next picture from right to left")
    func leftGoesToTheNextPictureFromRightToLeft() async throws {
        let picked = try await pictures(pickedBy: .leftArrow, .rightToLeft)
        #expect(picked == ["next"])
    }

    @Test("Right goes to the previous picture from right to left")
    func rightGoesToThePreviousPictureFromRightToLeft() async throws {
        let picked = try await pictures(pickedBy: .rightArrow, .rightToLeft)
        #expect(picked == ["previous"])
    }

    @Test("Left goes to the previous picture from left to right")
    func leftGoesToThePreviousPictureFromLeftToRight() async throws {
        let picked = try await pictures(pickedBy: .leftArrow, .leftToRight)
        #expect(picked == ["previous"])
    }

    /// The pictures the lightbox asks to show for a press of `key` on the
    /// middle one of three, laid out in `direction`.
    private func pictures(
        pickedBy key: HostedInput.Key,
        _ direction: LayoutDirection
    ) async throws -> [String] {
        // The catalog serves no picture: the keys need none.
        let images = ImageStore(fetchRemoteImage: { _, _ in nil })
        let items = ["previous", "shown", "next"]
            .map { name in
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
        var picked: [String] = []
        let size = NSSize(width: 600, height: 500)
        try await SnapshotTestSupport.withHostedWindow(
            MacLightbox(
                place: LightboxPlace(
                    items: items,
                    current: items[1],
                    neighbors: LightboxNeighbors(
                        previous: items[0].id,
                        next: items[2].id
                    )
                ),
                load: LightboxImageLoad(),
                onSelect: { picked.append($0) },
                onDismiss: {}
            )
            .frame(width: size.width, height: size.height)
            .environment(images)
            .environment(BugReports.recording())
            .environment(\.layoutDirection, direction),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try HostedInput.keyDown(key, in: window)
        }
        return picked
    }
}
