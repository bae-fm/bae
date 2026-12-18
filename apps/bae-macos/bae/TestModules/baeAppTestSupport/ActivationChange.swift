import AppKit

/// Whether the app's activation changed while an interaction test counted:
/// another app that takes the focus, or the app taking it, makes the window
/// lay out once more, work that no user action caused, so such a count is no
/// measurement. A count during a turn runs in the active app, and one outside
/// a turn in the inactive app.
@MainActor
final class ActivationChange {
    /// Whether the app was active as the count began.
    private let wasActive = NSApp.isActive
    private var changed = false
    /// The app that became active, and when the Mac's last click, key or
    /// scroll came before that.
    private var cause: String?
    private var observers: [(NotificationCenter, NSObjectProtocol)] = []

    init() {
        for change in [
            NSApplication.didResignActiveNotification,
            NSApplication.didBecomeActiveNotification,
        ] {
            observers.append(
                (
                    NotificationCenter.default,
                    NotificationCenter.default.addObserver(
                        forName: change,
                        object: NSApp,
                        queue: .main
                    ) { [weak self] _ in
                        MainActor.assumeIsolated { self?.changed = true }
                    }
                )
            )
        }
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

    /// Notes `app` as the cause when its activation is the change: another
    /// app's for a count in the active app, this app's for one outside it.
    private func activated(_ app: NSRunningApplication?) {
        let isThisApp = app == NSRunningApplication.current
        guard cause == nil, isThisApp != wasActive else { return }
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

    /// Throws that the app's activation changed during the count of
    /// `interaction`, named in words, with the app that became active.
    func requireKept(during interaction: String) throws {
        if changed || NSApp.isActive != wasActive {
            throw ActivationChanged(
                interaction: interaction,
                wasActive: wasActive,
                cause: cause
            )
        }
    }
}
