import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import XCTest

@testable import IosApp
@testable import IosServices

/// The app's own session over the fake core: the `AppSessionHolder` that
/// `ContentView` shows, over a fake host that lists `libraries`, opening each
/// library as a `FakeAppHandle` whose albums `albums` gives, so a test runs
/// the app's own opening, switching, closing and removing.
@MainActor
struct FakeSession {
    let host: FakeBridgeHost
    let holder: AppSessionHolder
    /// Where the session hears what happens to the app. The session has its
    /// own: a notification a test posts to the default center reaches UIKit
    /// too, which ends a test host on a Mac.
    let notifications = NotificationCenter()
    /// The background tasks the session began and ended.
    let backgroundTasks = BackgroundTaskCalls()
    /// The bugs the session reported.
    let reporter: RecordingBugReporter

    /// The answers the fake owes and the calls it recorded.
    var line: OwedAnswers { host.line }

    init(
        libraries: [BridgeLibrary],
        albums: @escaping @Sendable (String) -> [FakeAlbumPage]
    ) {
        host = FakeBridgeHost(libraries: libraries)
        reporter = RecordingBugReporter()
        let wiring = host.wiring(albums: albums)
        let bugReports = BugReports(reporter)
        holder = AppSessionHolder(
            launch: .ready(host, .none),
            environment: [:],
            diagnostics: FakeBridgeDiagnostics(line: host.line),
            bugReports: bugReports,
            notifications: notifications,
            backgroundTasks: backgroundTasks.tasks,
            wiring: wiring,
            setup: host.librarySetup(
                deviceName: "iPhone",
                wiring: wiring,
                bugReporter: bugReports
            )
        )
    }

    /// The window of the app's root view, with the app's appearance.
    var view: some View {
        ContentView(holder: holder).appAppearance()
    }

    /// Closes the library the session still has open as the app does, which
    /// ends its reads and the wait for a copy reset.
    func close() async {
        guard let open = holder.current else { return }
        let failure = await UnansweredCommand.run(counting: line.unanswered) {
            await holder.closeShowing(open)
        }
        XCTAssertNil(failure)
    }
}
