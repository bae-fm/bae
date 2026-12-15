import AppKit

@testable import baeWorkBudgets

/// Whether the app lost activation while an interaction test counted: another
/// app that takes focus makes the window lay out once more, work that no user
/// action caused, so such a count is no measurement.
@MainActor
final class ActivationLoss {
    /// The app lost activation or was inactive when the count began.
    private var lost = !NSApp.isActive
    private var observer: NSObjectProtocol?

    init() {
        observer = NotificationCenter.default.addObserver(
            forName: NSApplication.didResignActiveNotification,
            object: NSApp,
            queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.lost = true }
        }
    }

    /// Stops watching for the loss.
    func stop() {
        if let observer { NotificationCenter.default.removeObserver(observer) }
        observer = nil
    }

    /// Throws that the app lost activation during the count of
    /// `interaction`, named in words.
    func requireKept(during interaction: String) throws {
        if lost || !NSApp.isActive {
            throw Lost(interaction: interaction)
        }
    }

    struct Lost: Error, CustomStringConvertible {
        let interaction: String

        var description: String {
            "the app lost activation during the count of \(interaction)"
        }
    }
}
