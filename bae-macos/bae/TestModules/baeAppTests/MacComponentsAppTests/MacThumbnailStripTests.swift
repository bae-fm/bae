import AppKit
import BaeKit
import SwiftUI
import Testing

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
            host.rootView = view(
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

    /// The horizontal centre of the thumbnail named `name`, in the window's
    /// coordinates.
    private func centre(of name: String, in window: NSWindow) throws -> CGFloat?
    {
        try AccessibilityTree.read(of: window, subject: "the strip").nodes
            .first { $0.controlName == name }
            .map { $0.center(in: window).x }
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
