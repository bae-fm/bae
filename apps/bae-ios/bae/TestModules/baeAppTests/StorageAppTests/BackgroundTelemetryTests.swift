import BaeKit
import BaeKitStore
import FakeCore
import XCTest

@testable import IosApp
@testable import IosServices
@testable import ShotsHarness
@testable import baeAppTestSupport

/// The telemetry bae has not sent yet goes out as it goes to the background.
///
/// Spec, §11.2 *Telemetry is typed*.
final class BackgroundTelemetryTests: XCTestCase {
    @MainActor
    func testGoingToTheBackgroundSendsTheTelemetry() async throws {
        let session = FakeSession(libraries: []) { _ in [] }
        try await goToTheBackground(
            telling: session.notifications,
            running: session.backgroundTasks
        )
        XCTAssertEqual(session.backgroundTasks.begun, ["Send telemetry"])
        XCTAssertEqual(session.line.calls.all.map(\.name), ["flushTelemetry"])
        // The holder observes the notification only while it lives.
        withExtendedLifetime(session.holder) {}
    }

    @MainActor
    func testAFailedLaunchSendsItsTelemetryToo() async throws {
        let line = OwedAnswers()
        let notifications = NotificationCenter()
        let backgroundTasks = BackgroundTaskCalls()
        let holder = AppSessionHolder(
            launch: .failed(
                ScreenFailure(step: .startup, error: DisplayError(line: "Something went wrong."))
            ),
            environment: [:],
            diagnostics: FakeBridgeDiagnostics(line: line),
            bugReports: BugReports(RecordingBugReporter()),
            notifications: notifications,
            backgroundTasks: backgroundTasks.tasks
        )
        try await goToTheBackground(telling: notifications, running: backgroundTasks)
        XCTAssertEqual(line.calls.all.map(\.name), ["flushTelemetry"])
        withExtendedLifetime(holder) {}
    }

    /// Tell the app it went to the background, as UIKit does, and wait for
    /// the background task it runs in to end.
    @MainActor
    private func goToTheBackground(
        telling notifications: NotificationCenter,
        running backgroundTasks: BackgroundTaskCalls
    ) async throws {
        notifications.post(
            name: UIApplication.didEnterBackgroundNotification,
            object: UIApplication.shared
        )
        try await Wait.until { backgroundTasks.ended == ["Send telemetry"] }
    }
}
