import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGalleryTestSupport
@testable import baeTestSupport

extension CoverLightboxTests {
    @Test(
        "A read of the pictures that fails closes the lightbox",
        AppHost.foreground
    )
    func aReadThatFailsClosesTheLightbox() async throws {
        try await withFailingSheet { window, host, read in
            try HostedInput.keyEquivalent(.space, in: host)
            _ = try await LayerPanels.top(modals)

            read.values.owe(failure: Self.offline)
            try await Wait.untilSettled(window: window, fake: answers)

            try await LayerPanels.closed(modals)
            try await expectReason(in: window)
        }
    }

    @Test(
        "A lightbox opened over a failed read closes when the next fails",
        AppHost.foreground
    )
    func aSecondFailedReadClosesTheLightbox() async throws {
        try await withFailingSheet { window, host, read in
            read.values.owe(failure: Self.offline)
            try await Wait.untilSettled(window: window, fake: answers)
            try await expectReason(in: window)
            try HostedInput.keyEquivalent(.space, in: host)
            let panel = try await LayerPanels.top(modals)
            try await LayerPanels.focused(panel)

            // Core refuses the next picture's read as the arrow asks for it.
            read.refusal.change { $0 = Self.offline }
            try HostedInput.keyDown(.rightArrow, in: panel)

            try await LayerPanels.closed(modals)
            try await expectReason(in: window)
        }
    }

    private static let offline = BridgeError.Diagnostic(
        category: .network,
        detail: "offline"
    )

    /// The sheet says why its read failed.
    private func expectReason(in window: NSWindow) async throws {
        let reason = try #require(DisplayError(Self.offline)).line
        try await Wait.untilSettled(window: window, fake: answers)
        #expect(
            try AccessibilityTree.read(of: window, subject: "the sheet")
                .nodes.contains { $0.namesAndValueWords.contains(reason) }
        )
    }

    /// A read of a candidate's pictures that owes an answer to each request,
    /// until the test fails it through `values` or sets the `refusal` it
    /// throws.
    private struct FailingRead {
        let values:
            PullQueue<
                KeyedDetailDelivery<BridgeCoverGallery, GalleryRequest<Data>>
            >
        let gallery: BridgeCoverGallery
        let refusal = Recorded<(any Error)?>(nil)

        var query: KeyedDetailQuery<BridgeCoverGallery, GalleryRequest<Data>> {
            KeyedDetailQuery(
                setId: { [values, gallery, refusal] request in
                    if let error = refusal.value { throw error }
                    values.owe(
                        KeyedDetailDelivery(
                            id: request,
                            value: gallery.shown(focus: request.focus)
                        )
                    )
                },
                values: PulledValues(
                    read: { [values] in try await values.next() },
                    cancel: { [values] in values.cancel() }
                )
            )
        }
    }

    /// Hosts the Change cover sheet over a read the test can fail, once its
    /// pictures show, and runs `body` on its window.
    private func withFailingSheet(
        _ body: (NSWindow, NSView, FailingRead) async throws -> Void
    ) async throws {
        defer { answers.close() }
        let read = FailingRead(
            values: PullQueue(
                line: answers,
                arguments: .nothing,
                owesFirstAnswer: true
            ),
            gallery: CoverGalleryFixture.coverGallery()
        )
        let images = CoverGalleryFixture.imageStore(line: answers)
        let size = NSSize(width: 960, height: 700)
        try await SnapshotTestSupport.withHostedWindow(
            MacAlbumChangeCover(
                owner: .candidate(key: Data(), open: { read.query }),
                lightboxLoad: LightboxImageLoad(),
                counting: nil,
                changeTasks: .uncounted,
                refreshCovers: {},
                onSelect: { _ in },
                onDone: {}
            )
            .environment(UiStore())
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
            .frame(width: size.width, height: size.height),
            size: size,
            fake: answers
        ) { window, host in
            try await body(window, host, read)
        }
    }
}
