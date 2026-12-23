import AppKit
import BaeKit
import Combine
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import MacComponents
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// An alert that states a failure stays until the person answers it, also
/// when the sheet or layer under it closes or the view that raised it goes
/// away.
extension SystemAlertTests {
    /// A window with a sheet, whose failure alert is raised by the window's
    /// view and not by the sheet's.
    private struct FailedUnderASheet: View {
        @Bindable
        var failed: Failed
        @Bindable
        var sheet: Sheet

        var body: some View {
            Color.clear
                .errorAlert("Error", error: $failed.error)
                .sheet(isPresented: $sheet.isPresented) {
                    Color.clear.frame(width: 300, height: 200)
                }
        }
    }

    @MainActor
    @Observable
    final class Failed {
        var error: DisplayError?
    }

    @Test(
        "a failure's alert shows again on the window when the sheet under it closes",
        AppHost.foreground
    )
    func aFailureAlertOutlivesItsSheet() async throws {
        let failed = Failed()
        let sheet = Sheet()
        try await SnapshotTestSupport.withHostedWindow(
            FailedUnderASheet(failed: failed, sheet: sheet)
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let under = try #require(autoreleasepool { window.attachedSheet })
            failed.error = DisplayError(line: "Could not reach the cloud.")
            #expect(
                await SnapshotTestSupport.windowsHold {
                    under.attachedSheet != nil
                },
                "the alert is raised on the sheet"
            )
            sheet.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet.map { $0 !== under } == true
                },
                "the alert shows again on the window"
            )
            #expect(failed.error != nil, "the failure is not dismissed")
            let alert = try #require(autoreleasepool { window.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil && failed.error == nil
                },
                "the answer dismisses the failure"
            )
        }
    }

    /// A window with a sheet whose own view raises a failure and holds it,
    /// as the Storage sheet's file table does.
    private struct RaisedInsideASheet: View {
        let failures: PassthroughSubject<DisplayError, Never>
        @Bindable
        var sheet: Sheet
        var raiserGone: () -> Void = {}

        var body: some View {
            Color.clear
                .sheet(isPresented: $sheet.isPresented) {
                    Group {
                        if sheet.holdsRaiser {
                            FailingContent(failures: failures)
                                .onDisappear(perform: raiserGone)
                        }
                    }
                    .frame(width: 300, height: 200)
                }
        }
    }

    private struct FailingContent: View {
        let failures: PassthroughSubject<DisplayError, Never>
        @State
        private var error: DisplayError?

        var body: some View {
            Color.clear
                .errorAlert("Error", error: $error)
                .onReceive(failures) { error = $0 }
        }
    }

    @Test(
        "the alert of a failure that a sheet's own view raises shows again on the window when the sheet closes",
        AppHost.foreground
    )
    func aFailureAlertRaisedInsideASheetOutlivesIt() async throws {
        let failures = PassthroughSubject<DisplayError, Never>()
        let sheet = Sheet()
        try await SnapshotTestSupport.withHostedWindow(
            RaisedInsideASheet(failures: failures, sheet: sheet)
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let under = try #require(autoreleasepool { window.attachedSheet })
            failures.send(DisplayError(line: "Could not reach the cloud."))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    under.attachedSheet != nil
                },
                "the alert is raised on the sheet"
            )
            sheet.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet.map { $0 !== under } == true
                },
                "the alert shows again on the window"
            )
            let alert = try #require(autoreleasepool { window.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil
                },
                "the answer closes the alert"
            )
        }
    }

    @Test(
        "a failure's alert on a sheet stays when the view that raised it goes away",
        AppHost.foreground
    )
    func aFailureAlertOnASheetOutlastsItsView() async throws {
        let failures = PassthroughSubject<DisplayError, Never>()
        let sheet = Sheet()
        var raiserGone = false
        try await SnapshotTestSupport.withHostedWindow(
            RaisedInsideASheet(failures: failures, sheet: sheet) {
                raiserGone = true
            }
            .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let under = try #require(autoreleasepool { window.attachedSheet })
            failures.send(DisplayError(line: "Could not reach the cloud."))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    under.attachedSheet != nil
                },
                "the alert is raised on the sheet"
            )
            sheet.holdsRaiser = false
            #expect(
                await SnapshotTestSupport.windowsHold { raiserGone },
                "the view that raised the alert is gone"
            )
            let alert = try #require(autoreleasepool { under.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    under.attachedSheet == nil
                },
                "the answer closes the alert"
            )
        }
    }

    @Test(
        "a failure's alert shows again when the sheet under it closes while its window is minimized",
        AppHost.foreground
    )
    func aFailureAlertOutlivesTheSheetOfAMinimizedWindow() async throws {
        let failed = Failed()
        let sheet = Sheet()
        try await SnapshotTestSupport.withHostedWindow(
            FailedUnderASheet(failed: failed, sheet: sheet)
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400),
            styleMask: [.titled, .miniaturizable]
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let under = try #require(autoreleasepool { window.attachedSheet })
            failed.error = DisplayError(line: "Could not reach the cloud.")
            #expect(
                await SnapshotTestSupport.windowsHold {
                    under.attachedSheet != nil
                },
                "the alert is raised on the sheet"
            )
            autoreleasepool { window.miniaturize(nil) }
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.isMiniaturized && !under.isVisible
                },
                "the window is minimized, with its sheet"
            )
            #expect(autoreleasepool { window.attachedSheet } === under)
            sheet.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet.map { $0 !== under } == true
                },
                "the alert shows again on the window"
            )
            autoreleasepool { window.deminiaturize(nil) }
            #expect(
                await SnapshotTestSupport.windowsHold {
                    !window.isMiniaturized
                },
                "the window is back"
            )
            let alert = try #require(autoreleasepool { window.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil && failed.error == nil
                },
                "the answer dismisses the failure"
            )
        }
    }

    /// A window with a sheet that holds a pop-up whose menu cannot open: the
    /// view it is to open under is in no window.
    private struct PopUpOnASheet: View {
        @Bindable
        var sheet: Sheet

        var body: some View {
            Color.clear
                .sheet(isPresented: $sheet.isPresented) {
                    MacPopUpButton(
                        "Share with",
                        selection: .constant("Only me")
                    ) {
                        MacPopUpOption(verbatim: "Only me", value: "Only me")
                    }
                    .environment(\.popUpMenuAnchor, WindowAnchor())
                    .environment(BugReports.recording())
                    .frame(width: 300, height: 200)
                }
        }
    }

    @Test(
        "the alert of a pop-up that cannot open its menu shows again when the sheet under it closes",
        AppHost.foreground
    )
    func aPopUpsFailureAlertOutlivesItsSheet() async throws {
        let sheet = Sheet()
        try await SnapshotTestSupport.withHostedWindow(
            PopUpOnASheet(sheet: sheet).modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let under = try #require(autoreleasepool { window.attachedSheet })
            let content = try #require(autoreleasepool { under.contentView })
            try HostedInput.click(
                at: NSPoint(x: content.bounds.midX, y: content.bounds.midY),
                in: content
            )
            #expect(
                await SnapshotTestSupport.windowsHold {
                    under.attachedSheet != nil
                },
                "the alert is raised on the sheet"
            )
            sheet.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet.map { $0 !== under } == true
                },
                "the alert shows again on the window"
            )
            let alert = try #require(autoreleasepool { window.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil
                },
                "the answer closes the alert"
            )
        }
    }

    /// A window with a layer over it, as the audio preview is, whose failure
    /// alert is raised by the window's view and not by the layer's content.
    private struct FailedUnderALayer: View {
        @Bindable
        var failed: Failed
        @Bindable
        var layer: Layered

        var body: some View {
            Color.clear
                .errorAlert("Error", error: $failed.error)
                .macLayers(
                    layer.isPresented
                        ? [MacLayer(id: "preview") { Color.clear }] : []
                )
        }
    }

    @MainActor
    @Observable
    final class Layered {
        var isPresented = true
    }

    @Test(
        "a failure's alert shows again on the window when the layer under it closes",
        AppHost.foreground
    )
    func aFailureAlertOutlivesItsLayer() async throws {
        let failed = Failed()
        let layer = Layered()
        try await SnapshotTestSupport.withHostedWindow(
            FailedUnderALayer(failed: failed, layer: layer)
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            #expect(
                await SnapshotTestSupport.windowsHold {
                    !modals.panels.isEmpty
                },
                "the layer is up"
            )
            let panel = try #require(modals.panels.last)
            failed.error = DisplayError(line: "Could not reach the cloud.")
            #expect(
                await SnapshotTestSupport.windowsHold {
                    panel.attachedSheet != nil
                },
                "the alert is raised on the layer"
            )
            layer.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    modals.panels.isEmpty && window.attachedSheet != nil
                },
                "the alert shows again on the window"
            )
            #expect(failed.error != nil, "the failure is not dismissed")
            let alert = try #require(autoreleasepool { window.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil && failed.error == nil
                },
                "the answer dismisses the failure"
            )
        }
    }

    /// A window with a layer whose own content raises a failure and holds it.
    private struct RaisedInsideALayer: View {
        let failures: PassthroughSubject<DisplayError, Never>
        @Bindable
        var layer: Layered
        /// Runs once the layer's content is there to hear a failure.
        let raiserShown: () -> Void

        var body: some View {
            Color.clear
                .macLayers(
                    layer.isPresented
                        ? [
                            MacLayer(id: "layer") {
                                FailingContent(failures: failures)
                                    .onAppear(perform: raiserShown)
                            }
                        ] : []
                )
        }
    }

    @Test(
        "the alert of a failure that a layer's own content raises shows again on the window when the layer closes",
        AppHost.foreground
    )
    func aFailureAlertRaisedInsideALayerOutlivesIt() async throws {
        let failures = PassthroughSubject<DisplayError, Never>()
        let layer = Layered()
        var raiserShown = false
        try await SnapshotTestSupport.withHostedWindow(
            RaisedInsideALayer(failures: failures, layer: layer) {
                raiserShown = true
            }
            .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            #expect(
                await SnapshotTestSupport.windowsHold { raiserShown },
                "the layer is up, with its content"
            )
            let panel = try #require(modals.panels.last)
            failures.send(DisplayError(line: "Could not reach the cloud."))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    panel.attachedSheet != nil
                },
                "the alert is raised on the layer"
            )
            layer.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    modals.panels.isEmpty && window.attachedSheet != nil
                },
                "the alert shows again on the window"
            )
            let alert = try #require(autoreleasepool { window.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil
                },
                "the answer closes the alert"
            )
        }
    }

    /// A window with a sheet that has a layer over it, as the Change cover
    /// sheet has its lightbox, whose failure alert is raised by the window's
    /// view.
    private struct FailedUnderALayerOnASheet: View {
        @Bindable
        var failed: Failed
        @Bindable
        var sheet: Sheet

        var body: some View {
            Color.clear
                .errorAlert("Error", error: $failed.error)
                .sheet(isPresented: $sheet.isPresented) {
                    Color.clear
                        .frame(width: 300, height: 200)
                        .macLayers([
                            MacLayer(id: "lightbox", cover: .presentingView) {
                                Color.clear
                            }
                        ])
                }
        }
    }

    @Test(
        "a failure's alert shows again on the window when the sheet under its layer closes",
        AppHost.foreground
    )
    func aFailureAlertOutlivesTheSheetUnderItsLayer() async throws {
        let failed = Failed()
        let sheet = Sheet()
        try await SnapshotTestSupport.withHostedWindow(
            FailedUnderALayerOnASheet(failed: failed, sheet: sheet)
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let under = try #require(autoreleasepool { window.attachedSheet })
            #expect(
                await SnapshotTestSupport.windowsHold {
                    !modals.panels.isEmpty
                },
                "the layer is up"
            )
            let panel = try #require(modals.panels.last)
            failed.error = DisplayError(line: "Could not reach the cloud.")
            #expect(
                await SnapshotTestSupport.windowsHold {
                    panel.attachedSheet != nil
                },
                "the alert is raised on the layer"
            )
            sheet.isPresented = false
            #expect(
                await SnapshotTestSupport.windowsHold {
                    modals.panels.isEmpty
                        && window.attachedSheet.map { $0 !== under } == true
                },
                "the alert shows again on the window"
            )
            #expect(failed.error != nil, "the failure is not dismissed")
            let alert = try #require(autoreleasepool { window.attachedSheet })
            HostedInput.press(try #require(buttons(in: alert)["OK"]))
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil && failed.error == nil
                },
                "the answer dismisses the failure"
            )
        }
    }
}
