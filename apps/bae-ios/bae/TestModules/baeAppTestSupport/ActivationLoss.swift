import FakeCore
import UIKit

@testable import ShotsHarness

/// Whether the app lost activation while an interaction test counted: another
/// app that takes focus makes the window lay out once more, work that no user
/// action caused, so such a count is no measurement.
@MainActor
final class ActivationLoss: ActivationWatch {
    /// The app lost activation or was inactive when the count began.
    private var lost = UIApplication.shared.applicationState != .active
    private var observer: NSObjectProtocol?

    init() {
        observer = NotificationCenter.default.addObserver(
            forName: UIApplication.willResignActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.lost = true }
        }
    }

    /// Watches from the moment the app is active, which the person's input
    /// needs: waits for the activation of an app that is not, and fails when
    /// it does not come.
    static func whenActive() async throws -> ActivationLoss {
        if UIApplication.shared.applicationState != .active {
            try await untilBecomesActive()
        }
        return ActivationLoss()
    }

    /// Waits for UIKit's notice that the app became active, and throws when
    /// it does not come within `activationDeadline`.
    private static func untilBecomesActive() async throws {
        try await withThrowingTaskGroup(of: Void.self) { group in
            let notices = NotificationCenter.default.notifications(
                named: UIApplication.didBecomeActiveNotification
            )
            group.addTask {
                for await _ in notices { return }
            }
            group.addTask {
                try await Task.sleep(for: activationDeadline)
                throw ActivationNeverCame()
            }
            // The app may have become active between the check and the
            // subscription, which no notice would follow.
            if UIApplication.shared.applicationState == .active {
                group.cancelAll()
                return
            }
            try await group.next()
            group.cancelAll()
        }
    }

    private nonisolated static let activationDeadline = Duration.seconds(30)

    private struct ActivationNeverCame: Error, CustomStringConvertible {
        var description: String {
            "the app did not become active within 30 seconds"
        }
    }

    func stop() {
        if let observer { NotificationCenter.default.removeObserver(observer) }
        observer = nil
    }

    func requireKept(during interaction: String) throws {
        if lost || UIApplication.shared.applicationState != .active {
            throw ActivationLost(interaction: interaction)
        }
    }
}
