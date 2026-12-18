import AppKit
import FakeCore

/// Whether the app lost activation while an interaction test counted: another
/// app that takes focus makes the window lay out once more, work that no user
/// action caused, so such a count is no measurement.
@MainActor
final class ActivationLoss: ActivationWatch {
    /// The app lost activation or was inactive when the count began.
    private var lost = !NSApp.isActive
    /// The app that became active in place of this one, and when the Mac's
    /// last click, key or scroll came before that.
    private var cause: String?
    private var observers: [(NotificationCenter, NSObjectProtocol)] = []

    init() {
        if lost { cause = Self.cause(NSWorkspace.shared.frontmostApplication) }
        observers.append(
            (
                NotificationCenter.default,
                NotificationCenter.default.addObserver(
                    forName: NSApplication.didResignActiveNotification,
                    object: NSApp,
                    queue: .main
                ) { [weak self] _ in
                    MainActor.assumeIsolated { self?.lost = true }
                }
            )
        )
        let workspace = NSWorkspace.shared.notificationCenter
        observers.append(
            (
                workspace,
                workspace.addObserver(
                    forName: NSWorkspace.didActivateApplicationNotification,
                    object: nil,
                    queue: .main
                ) { [weak self] notice in
                    let app =
                        notice.userInfo?[NSWorkspace.applicationUserInfoKey]
                        as? NSRunningApplication
                    MainActor.assumeIsolated { self?.activated(app) }
                }
            )
        )
    }

    private func activated(_ app: NSRunningApplication?) {
        guard cause == nil, app != NSRunningApplication.current else { return }
        cause = Self.cause(app)
    }

    /// Names `app` and the time since the last click, key or scroll that reached
    /// the Mac's input system, which tells the person's input apart from an
    /// app that activates itself.
    private static func cause(_ app: NSRunningApplication?) -> String {
        let name =
            app.map {
                "\($0.localizedName ?? "an app") (\($0.bundleIdentifier ?? "no bundle id"), pid \($0.processIdentifier))"
            } ?? "no app"
        let presses: [CGEventType] = [
            .leftMouseDown, .rightMouseDown, .otherMouseDown, .keyDown,
            .scrollWheel,
        ]
        let input = presses.reduce(Double.infinity) { latest, press in
            min(
                latest,
                CGEventSource.secondsSinceLastEventType(
                    .hidSystemState,
                    eventType: press
                )
            )
        }
        return
            "\(name) became active \(String(format: "%.2f", input)) s after the Mac's last click, key or scroll"
    }

    /// Stops watching for the loss.
    func stop() {
        for (center, observer) in observers {
            center.removeObserver(observer)
        }
        observers = []
    }

    /// Throws that the app lost activation during the count of
    /// `interaction`, named in words, with the app that took it.
    func requireKept(during interaction: String) throws {
        if lost || !NSApp.isActive {
            throw ActivationLost(interaction: interaction, cause: cause)
        }
    }
}
