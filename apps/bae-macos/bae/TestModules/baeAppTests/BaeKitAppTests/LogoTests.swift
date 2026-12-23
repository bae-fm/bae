import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
struct LogoTests {
    /// One image named "bae" covers the sheep and the word, as on the board:
    /// the sheep's 120 points wide, and as tall as the sheep's 111.99, the
    /// gap's 7 and the word's 29 together. The accessibility frame rounds its
    /// edges out to the pixel grid.
    @Test(arguments: [false, true])
    func oneImageNamesTheSheepAndTheWord(bob: Bool) async throws {
        let size = CGSize(width: 280, height: 180)
        let view = Logo(size: 120, bob: bob, glow: true)
            .frame(width: size.width, height: size.height)
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            try await SnapshotTestSupport.settle(host)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "the logo"
            )
            let images = tree.nodes.filter {
                $0.role == NSAccessibility.Role.image.rawValue
            }
            #expect(images.map { $0.description ?? $0.title } == ["bae"])
            let mark = try #require(images.first)
            #expect(mark.frame.width == 120)
            #expect(abs(mark.frame.height - 148) <= 0.5)
        }
    }
}
