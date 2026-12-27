import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import WelcomeScreen
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags the welcome window's edge. The scroll view gives the
/// content its room in its own layout, so no step of the drag builds the
/// screen's content again.
@MainActor
@Suite("A live resize of the welcome window")
struct MacWelcomeResizeTests {
    private static let size = NSSize(width: 690, height: 600)

    @Test("Resizing the window builds the welcome content no more often")
    func resizeBuildsNoContent() async throws {
        let recorder = MotionRecorder()
        let listings = WelcomeListings()
        let view = MacWelcomeHome(
            loadError: nil,
            canDeleteActiveLibrary: true,
            onOpenLibrary: { _ in },
            onFinishReplacement: { _, _ in },
            onResetFromCloud: { _ in },
            onRetry: { _ in },
            unreadableInstallation: nil,
            onDiscardInstallation: { _ in },
            onCreate: {},
            restoreCodes: { _, _, _ in EmptyView() },
            onScanCode: {},
            onEnterCode: {},
            listings: listings
        )
        .environment(LibrarySetup.stub())
        .environment(PreviewData.welcomeRemovals())
        .motionRecorder(recorder)
        // The logo holds still, so the hosted window settles.
        .environment(\.clockNow, Date(timeIntervalSinceReferenceDate: 0))
        try await SnapshotTestSupport.withHostedWindow(
            view,
            size: Self.size
        ) { window, host in
            // An empty list of codes changes no frame, so a still screen may
            // yet wait for it.
            try await Wait.until {
                listings.localLibraries.value != nil
                    && listings.savedCodes.list.value != nil
            }
            try await SnapshotTestSupport.settle(host)
            let before = try recorder.viewWork.bodies(of: "MacWelcomeHome")
            try await HostedResize.narrow(window, steps: 30, stride: 10)
            try await HostedResize.shorten(window, steps: 30, stride: 4)
            try await SnapshotTestSupport.settle(host)
            let built =
                try recorder.viewWork.bodies(of: "MacWelcomeHome") - before
            #expect(
                built == 0,
                "the screen ran its body \(built) times in 60 steps"
            )
        }
    }
}
