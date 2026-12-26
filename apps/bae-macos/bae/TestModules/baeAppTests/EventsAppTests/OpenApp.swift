import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Fixtures
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The app with its first library open in its primary window over a fake core,
/// and the Settings and Storage Manager windows that the app makes, which a
/// test opens beside it.
@MainActor
struct OpenApp {
    static let firstId = "library-1"
    static let secondId = "library-2"
    static let firstRelease = "Low Tide Hours"
    static let secondRelease = "Second Release"

    let app: FakeApp
    let delegate: AppDelegate
    let main: NSWindow
    /// The work that the views of all the app's windows do.
    let counter: ViewWorkCounter
    /// The Storage Manager window's file panels.
    let panels = SystemPanel.Asked()

    /// Runs `body` over the app, on a Mac with two libraries, each with one
    /// release in its storage. `prepare` sets up the first library's fake.
    static func with(
        prepare: (FakeAppHandle) -> Void = { _ in },
        _ body: (OpenApp) async throws -> Void
    ) async throws {
        try await GridHost.alone {
            let storages = [
                firstId: storage(release: firstRelease),
                secondId: storage(release: secondRelease),
            ]
            let handle = FakeAppHandle(
                albumRows: [],
                transfers: try #require(storages[firstId]),
                libraryId: firstId
            )
            prepare(handle)
            try await FakeApp.with(handle: handle) { app in
                app.host.libraries = [
                    .fake(id: firstId, name: "First Home", isActive: true),
                    .fake(id: secondId, name: "Second Home"),
                ]
                let delegate = app.appDelegate(transfers: { libraryId in
                    guard let storage = storages[libraryId] else {
                        preconditionFailure("the Mac has no \(libraryId)")
                    }
                    return storage
                })
                try await PrimaryWindow.with(over: delegate) { main, counter in
                    let open = OpenApp(
                        app: app,
                        delegate: delegate,
                        main: main,
                        counter: counter
                    )
                    do {
                        try await open.settled()
                        try await body(open)
                        await open.closeSideWindows()
                    }
                    catch {
                        await open.closeSideWindows()
                        throw error
                    }
                }
            }
        }
    }

    /// A library's transfers and storage, which lists the release `title`.
    private static func storage(release title: String)
        -> FakeTransfers.Fixture
    {
        let row = PreviewData.storageRow(
            index: 1,
            title: title,
            artist: "Test Artist",
            status: .inStorage,
            actions: [.pin],
            fileCount: 1,
            totalSize: 30_000_000
        )
        return FakeTransfers.Fixture(storage: FakeStorageFixture(rows: [row]))
    }

    // MARK: Side windows

    /// Opens the app's Settings window, on the test's display.
    func openSettings() async throws -> HarnessWindow {
        let counter = counter
        let controller = delegate.makeSettingsWindow(
            framePlacement: nil,
            root: { $0.environment(\.viewWorkCounter, counter) }
        )
        delegate.settingsWindow = controller
        let window = try #require(controller.window)
        window.animationBehavior = .none
        try LeasedDisplay.put(window, at: .topLeft)
        return try await shown(controller, subject: "Settings")
    }

    /// Opens the app's Storage Manager window. A test that closes it keeps no
    /// reference to the returned window, whose controller keeps the content.
    func openStorageManager() async throws -> HarnessWindow {
        let counter = counter
        let panels = panels
        let controller = delegate.makeStorageManagerWindow(
            framePlacement: nil,
            root: {
                $0.environment(\.viewWorkCounter, counter)
                    .environment(\.filePanels, panels)
            }
        )
        delegate.storageManagerWindow = controller
        return try await shown(controller, subject: "the Storage Manager")
    }

    private func shown(
        _ controller: HostingWindowController,
        subject: String
    ) async throws -> HarnessWindow {
        let screen = HarnessWindow(
            controller: controller,
            on: app,
            target: app.service.mainAppMenuTarget,
            viewWork: counter,
            panels: panels,
            subject: subject,
            beside: [main]
        )
        try await HarnessWindow.show(screen.window)
        try await settled()
        return screen
    }

    private var sideWindows: [NSWindow] {
        [delegate.settingsWindow, delegate.storageManagerWindow]
            .compactMap { $0?.window }
    }

    /// The side windows on screen, which the app draws.
    private var shownSideWindows: [NSWindow] {
        sideWindows.filter(\.isVisible)
    }

    private func closeSideWindows() async {
        for window in sideWindows {
            if let sheet = window.attachedSheet { window.endSheet(sheet) }
            window.close()
            window.contentViewController = nil
        }
    }

    // MARK: Waiting

    /// Returns once every window of the app has settled and `condition` holds.
    func settled(
        until condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let delegate = delegate
        try await Wait.untilSettled(
            window: main,
            fake: app.line,
            condition,
            libraryChange: { delegate.libraryChange }
        )
        for window in shownSideWindows {
            try await Wait.untilSettled(window: window, fake: app.line)
        }
    }

    /// Returns once `condition` holds, while a call that the test holds keeps
    /// the app from settling.
    func shows(_ condition: @MainActor () throws -> Bool) async throws {
        try await Wait.untilIdle(
            before: ContinuousClock.now.advanced(by: .seconds(5)),
            file: #filePath,
            line: #line,
            condition
        )
    }

    /// Counts the work of `act` and of what it starts until the app has
    /// settled, and checks it against the budget of `interaction`.
    /// `condition`, which must then hold, is read after the count, so it may
    /// read the accessibility tree.
    func count(
        _ interaction: Interaction,
        _ act: () async throws -> Void,
        until condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        try await CountedInteraction.run(
            String(describing: interaction),
            counter: counter,
            settle: { try await settled() },
            body: {
                try await act()
                try await settled()
            }
        )
        WorkBudgets.expectWithin(interaction, counter: counter)
        try await settled(until: condition)
    }

    /// The words of `window`'s tree.
    func words(of window: NSWindow) throws -> [String] {
        try AccessibilityTree.layerNodes(in: window)
            .flatMap(\.namesAndValueWords)
    }

    func calls(_ name: String) -> [String] {
        app.line.calls.all.filter { $0.name == name }.map(\.arguments)
    }
}
