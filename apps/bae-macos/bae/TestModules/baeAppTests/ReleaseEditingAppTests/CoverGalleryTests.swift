import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGalleryTestSupport
@testable import baeTestSupport

/// The Change cover sheet's list of pictures (spec §4.1).
@MainActor
@Suite("Cover gallery")
struct CoverGalleryTests {
    private let answers = OwedAnswers()

    @Test(
        "A narrower window keeps the picture at the top of the list in view",
        AppHost.foreground
    )
    func aNarrowerWindowKeepsTheTopPictureInView() async throws {
        defer { answers.close() }
        let scans = (0..<40)
            .map { place in
                BridgeGalleryCover(
                    key: .file(fileId: "scan-\(place)"),
                    image: .local(file: CoverGalleryFixture.localFile),
                    label: .file(name: Self.name(place)),
                    choice: .offered(
                        selection: .releaseImage(fileId: "scan-\(place)")
                    )
                )
            }
        let images = CoverGalleryFixture.imageStore(line: answers)
        try await SnapshotTestSupport.withHostedWindow(
            CoverGalleryFixture(files: scans)
                .lightboxLayerEnvironment(images)
                .modalWindows(
                    ModalWindows(bugReporter: BugReports.recording())
                ),
            size: NSSize(width: 960, height: 700),
            fake: answers
        ) { window, host in
            let list = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            list.contentView.scroll(to: NSPoint(x: 0, y: 600))
            list.reflectScrolledClipView(list.contentView)
            try await Wait.untilSettled(window: window, fake: answers)

            // Where the list's top edge is, from the window's.
            let listTop =
                window.frame.height - list.convert(list.bounds, to: nil).maxY
            let before = try tiles(in: window)
            let top = try #require(
                before.first { $0.node.y + $0.node.height > listTop }
            )
            let row = before.filter { $0.node.y == top.node.y }.map(\.name)

            try await HostedResize.narrow(window, steps: 3, stride: 40)
            try await Wait.untilSettled(window: window, fake: answers)

            let after = try tiles(in: window)
            let kept = try #require(after.first { $0.name == top.name })
            // The rows were grouped again, and the picture is as far down
            // the list as it was.
            #expect(
                after.filter { $0.node.y == kept.node.y }.map(\.name) != row
            )
            #expect(abs(kept.node.y - top.node.y) < 1)
        }
    }

    private static func name(_ place: Int) -> String {
        "scan-\(place).png"
    }

    /// The tiles of the scans, in the list's order.
    private func tiles(in window: NSWindow) throws -> [(
        name: String, node: AccessibilityTree.Node
    )] {
        let nodes =
            try AccessibilityTree.read(
                of: window,
                subject: "the gallery"
            )
            .nodes
        return (0..<40)
            .compactMap { place in
                let name = Self.name(place)
                return nodes.first { $0.controlName == name }
                    .map { (name, $0) }
            }
    }
}
