import BaeKit
import BaeKitConcurrency
import BaeKitStore
import UIKit
import os.log

private let logger = Logger.bae("BackgroundTelemetry")

/// Sends the telemetry still buffered each time bae goes to the background,
/// before iOS suspends it. It observes for as long as it lives.
@MainActor
final class BackgroundTelemetry: NSObject {
    private let diagnostics: BridgeDiagnostics
    private let backgroundTasks: BackgroundTasks

    init(
        diagnostics: BridgeDiagnostics,
        notifications: NotificationCenter,
        backgroundTasks: BackgroundTasks
    ) {
        self.diagnostics = diagnostics
        self.backgroundTasks = backgroundTasks
        super.init()
        notifications.addObserver(
            self,
            selector: #selector(enteredBackground),
            name: UIApplication.didEnterBackgroundNotification,
            object: nil
        )
    }

    @objc
    private func enteredBackground() {
        backgroundTasks.run("Send telemetry") { [diagnostics] in
            do {
                // The call blocks its caller until the events are sent.
                try await DetachedWork.run { try diagnostics.flushTelemetry() }
            }
            catch {
                // Core keeps the events and sends them when bae runs again.
                logger.warning(
                    "Telemetry was not sent as bae went to the background: \(String(reflecting: error))"
                )
            }
        }
    }
}
