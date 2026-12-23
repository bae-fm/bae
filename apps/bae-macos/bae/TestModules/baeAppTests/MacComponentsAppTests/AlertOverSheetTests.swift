import AppKit
import BaeKit
import BaeKitViews
import Combine
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// An alert is never behind a sheet: raised while one is open, it is a sheet
/// on that sheet, which macOS keeps the person from reaching.
@MainActor
@Suite("Alerts over sheets", .serialized)
struct AlertOverSheetTests {
    /// The stack that every window of the test presents on.
    let modals = ModalWindows(
        animates: false,
        bugReporter: BugReports.recording()
    )

    /// A window that can host the shared error alert.
    private struct Window: View {
        let uiStore: UiStore
        let kind: ErrorAlertWindow
        let modals: ModalWindows

        var body: some View {
            Color.clear.errorAlert(uiStore, in: kind).modalWindows(modals)
        }
    }

    /// A sheet holding a `MacSheet`, as the app's sheets are.
    private func macSheet() -> NSPanel {
        let sheet = NSPanel(
            contentRect: NSRect(x: 0, y: 0, width: 300, height: 120),
            styleMask: [.titled],
            backing: .buffered,
            defer: false
        )
        sheet.isReleasedWhenClosed = false
        sheet.contentView = NSHostingView(
            rootView: MacSheet(
                "Sheet title",
                width: 300,
                content: { Text(verbatim: "Content") },
                footer: { EmptyView() }
            )
        )
        return sheet
    }

    @Test(
        "the shared error alert shows over an open sheet and is the frontmost window",
        AppHost.foreground
    )
    func theErrorAlertShowsOverTheSheet() async throws {
        try await HostedInApp.withUiStore {
            try await theErrorAlertShowsOverTheSheet(in: $0)
        }
    }

    /// The error the alert over the sheet shows.
    private static let unreachable = DisplayError(
        line: "Could not reach the cloud.",
        detail: "dns error"
    )

    /// The test over the app's own store of the error the alerts show.
    private func theErrorAlertShowsOverTheSheet(in uiStore: UiStore)
        async throws
    {
        try await SnapshotTestSupport.withHostedWindow(
            Window(uiStore: uiStore, kind: .main, modals: modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            window.identifier = ErrorAlertWindow.main.identifier
            let sheet = macSheet()
            autoreleasepool { window.beginSheet(sheet, completionHandler: nil) }
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            #expect(autoreleasepool { window.attachedSheet } === sheet)

            uiStore.showError(Self.unreachable)
            #expect(
                await SnapshotTestSupport.windowsHold {
                    sheet.attachedSheet != nil
                },
                "the alert is raised on the sheet"
            )
            // The alert is the top of the chain: a sheet on the sheet on the
            // window, so the window and the sheet are the ones blocked.
            let alert = try #require(autoreleasepool { sheet.attachedSheet })
            #expect(autoreleasepool { alert.sheetParent } === sheet)
            #expect(autoreleasepool { sheet.sheetParent } === window)

            // The keyboard: the alert is key.
            autoreleasepool { NSApp.activate(ignoringOtherApps: true) }
            #expect(
                await SnapshotTestSupport.windowsHold { NSApp.isActive },
                "the app is active"
            )
            #expect(
                await SnapshotTestSupport.windowsHold { alert.isKeyWindow },
                "the alert is key"
            )

            let shown = try #require(uiStore.error(in: .main))
            uiStore.dismissError(shown.id)
            #expect(
                await SnapshotTestSupport.windowsHold {
                    sheet.attachedSheet == nil
                },
                "the alert is withdrawn"
            )
            // The keyboard returns to the sheet the alert was on.
            #expect(
                await SnapshotTestSupport.windowsHold { sheet.isKeyWindow },
                "the key returned to the sheet"
            )
            autoreleasepool {
                window.endSheet(sheet)
                sheet.orderOut(nil)
                sheet.contentView = nil
            }
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
        }
    }

    /// A view that applies both forms of `macAlert` to its own state, which
    /// `asked` and `named` set, and tells `ran` of each run of its body.
    private struct Caller: View {
        let asked: PassthroughSubject<Bool, Never>
        let named: PassthroughSubject<String?, Never>
        let ran: () -> Void

        @State
        private var isAsking = false
        @State
        private var name: String?

        var body: some View {
            ran()
            return Color.clear
                .onReceive(asked) { isAsking = $0 }
                .onReceive(named) { name = $0 }
                .macAlert(isPresented: $isAsking) { alert("Asked") }
                .macAlert(item: $name) { alert($0) }
        }

        private func alert(_ title: String) -> (
            MacAlertWords, [MacAlertButton]
        ) {
            (
                MacAlertWords(title),
                [MacAlertButton("OK")]
            )
        }
    }

    /// A view that presents an asker's questions and tells `ran` of each run
    /// of its body.
    private struct AskerCaller: View {
        let asker: AlertAsker
        let ran: () -> Void

        var body: some View {
            ran()
            return Color.clear.presentsAlerts(of: asker)
        }
    }

    @Test(
        "raising a macAlert doesn't run the body of the view it is on",
        AppHost.foreground
    )
    func theCallerDoesNotReadTheBinding() async throws {
        let asked = PassthroughSubject<Bool, Never>()
        let named = PassthroughSubject<String?, Never>()
        var runs = 0
        try await SnapshotTestSupport.withHostedWindow(
            Caller(asked: asked, named: named) { runs += 1 }
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let first = runs

            asked.send(true)
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet != nil
                },
                "the alert is raised"
            )
            asked.send(false)
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil
                },
                "the alert is withdrawn"
            )
            named.send("Named")
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet != nil
                },
                "the item's alert is raised"
            )
            named.send(nil)
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet == nil
                },
                "the item's alert is withdrawn"
            )

            #expect(runs == first)
        }
    }

    @Test(
        "macAlert shows an alert that a view asks for before it has a window, once the view gets one",
        AppHost.foreground
    )
    func anAlertAskedForAtFirstBuildIsRaised() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear
                .macAlert(isPresented: .constant(true)) {
                    (MacAlertWords("Title"), [MacAlertButton("OK")])
                }
                .modalWindows(modals),
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            #expect(
                await SnapshotTestSupport.windowsHold {
                    window.attachedSheet != nil
                },
                "the alert is raised on the view's window"
            )
        }
    }
}
