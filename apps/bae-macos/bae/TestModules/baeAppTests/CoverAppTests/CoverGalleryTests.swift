import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGalleryTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The Change cover sheet's list of pictures (spec §3.7).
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

    @Test(
        "A second press on a tile drops the answer to the first, and Return saves the second",
        AppHost.foreground
    )
    func aQuickChangeEndsTheEarlierRead() async throws {
        try await HostedCoverSheet.open([
            HostedCoverSheet.file("front.png", isCover: true),
            HostedCoverSheet.file("back.png"),
            HostedCoverSheet.file("booklet.png"),
        ]) { sheet in
            let answers = sheet.answers
            try await sheet.component.interact(
                .coverSheet(.pressTwoTiles),
                callNames: [
                    "releaseGallery.setRelease", "releaseGallery.setRelease",
                    "fetchReleaseImageBytes",
                ]
            ) {
                try sheet.click(tile: "back.png")
                try await Wait.until { sheet.galleryRequests == 2 }
                try sheet.click(tile: "booklet.png")
                try await Wait.until { sheet.galleryRequests == 3 }
                // The first press's answer arrives after the second press.
                #expect(answers.handOnNext())
                try await Wait.until { answers.onTheirWay == 0 }
                try await SnapshotTestSupport.settle(sheet.host)
                #expect(try sheet.shows("1 of 3"))
            }
            #expect(try sheet.shows("3 of 3"))

            try await sheet.component.interact(
                .coverSheet(.saveWithReturn),
                calls: [
                    RecordedCall(
                        "changeCover",
                        "\(HostedCoverSheet.releaseId), \(BridgeCoverSelection.releaseImage(fileId: "booklet.png"))"
                    )
                ]
            ) {
                try HostedInput.keyEquivalent(.return, in: sheet.host)
            }
        }
    }

    @Test(
        "The arrow keys show the pictures before and after, and save no cover",
        AppHost.foreground
    )
    func arrowsBrowseWithoutSaving() async throws {
        try await HostedCoverSheet.open([
            HostedCoverSheet.file("front.png", isCover: true),
            HostedCoverSheet.file("back.png"),
        ]) { sheet in
            try await sheet.component.interact(
                .coverSheet(.browseWithArrow),
                callNames: [
                    "releaseGallery.setRelease", "fetchReleaseImageBytes",
                ]
            ) {
                try HostedInput.keyDown(.rightArrow, in: sheet.window)
            }
            #expect(try sheet.shows("2 of 2"))

            try await sheet.component.interact(
                .coverSheet(.browseWithArrow),
                callNames: ["releaseGallery.setRelease"]
            ) {
                try HostedInput.keyDown(.leftArrow, in: sheet.window)
            }
            #expect(try sheet.shows("1 of 2"))
            #expect(sheet.saves == 0)
        }
    }

    @Test(
        "A sheet closed while it looks up the catalogs drops the lookup and shows no alert",
        AppHost.foreground
    )
    func closingDuringARefreshChangesNothingLater() async throws {
        try await HostedCoverSheet.open(
            [HostedCoverSheet.file("front.png", isCover: true)],
            holding: ["refreshReleaseCovers"]
        ) { sheet in
            sheet.core.seedReleaseCoverRefreshFailure(
                .Diagnostic(category: .network, detail: "offline")
            )
            try await sheet.component.interact(
                .coverSheet(.closeDuringLookup),
                callNames: []
            ) {
                try sheet.component.click("Done")
            }
            #expect(try !sheet.shows("Change cover"))

            #expect(sheet.answers.handOnHeld(call: "refreshReleaseCovers"))
            try await sheet.component.settle()
            #expect(try !sheet.shows("Change cover"))
            #expect(sheet.uiStore.lastError == nil)
            #expect(sheet.saves == 0)
        }
    }

    @Test(
        "The left arrow on the first picture shows the last one",
        AppHost.foreground
    )
    func theArrowsGoRoundALongGallery() async throws {
        try await HostedCoverSheet.open(Self.scans) { sheet in
            try await sheet.component.interact(
                .coverSheet(.goRoundWithArrow),
                callNames: [
                    "releaseGallery.setRelease", "fetchReleaseImageBytes",
                ]
            ) {
                try HostedInput.keyDown(.leftArrow, in: sheet.window)
            }
            #expect(try sheet.shows("40 of 40"))

            try await sheet.component.interact(
                .coverSheet(.goRoundWithArrow),
                callNames: [
                    "releaseGallery.setRelease", "fetchReleaseImageBytes",
                ]
            ) {
                try HostedInput.keyDown(.leftArrow, in: sheet.window)
            }
            #expect(try sheet.shows("39 of 40"))
        }
    }

    @Test(
        "With one picture Previous image and Next image are off",
        AppHost.foreground,
        arguments: ["Previous image", "Next image"]
    )
    func theStepsAreOffWithOnePicture(label: String) async throws {
        try await HostedCoverSheet.open([
            HostedCoverSheet.file("front.png", isCover: true)
        ]) { sheet in
            #expect(try sheet.component.element(label).enabled == false)
            try await sheet.component.interact(
                .coverSheet(.clickStepThatIsOff),
                callNames: []
            ) {
                try sheet.component.click(label)
            }
        }
    }

    @Test(
        "A scroll loads the pictures that come near the view",
        AppHost.foreground
    )
    func aScrollLoadsThePicturesNearTheView() async throws {
        try await HostedCoverSheet.open(Self.scans) { sheet in
            // Three tiles to a row, four rows in view: the sheet asks for the
            // row below them, and none further down.
            #expect(sheet.asksFor("scan-00.png"))
            #expect(sheet.asksFor("scan-12.png"))
            #expect(!sheet.asksFor("scan-15.png"))
            let list = try #require(
                sheet.host.firstDescendant(ofType: NSScrollView.self)
            )

            try await sheet.component.interact(
                .coverSheet(.scrollPictures),
                callNames: Array(
                    repeating: "fetchReleaseImageBytes",
                    count: 3
                )
            ) {
                try HostedInput.sendScroll(
                    CGSize(width: 0, height: 150),
                    at: list.convert(
                        NSPoint(x: list.bounds.midX, y: list.bounds.midY),
                        to: nil
                    ),
                    in: sheet.window
                )
            }
            #expect(sheet.asksFor("scan-15.png"))
            #expect(!sheet.asksFor("scan-18.png"))
        }
    }

    /// Forty image files of the release, the first its saved cover.
    private static let scans = (0..<40)
        .map { place in
            HostedCoverSheet.file(
                String(format: "scan-%02d.png", place),
                isCover: place == 0
            )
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
