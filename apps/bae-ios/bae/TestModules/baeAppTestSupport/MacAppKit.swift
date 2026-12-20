import HostForeground
import UIKit
import XCTest

@testable import ShotsHarness

/// What AppKit shows of a hosted screen when the iPhone app runs on a Mac:
/// UIKit shows a menu as an AppKit menu and a confirmation dialog as an
/// AppKit alert, which no UIKit window holds, so VoiceOver's walk of the
/// screen's windows reaches neither. The iOS SDK declares no AppKit, so this
/// reaches AppKit's documented classes, methods and notifications by their
/// names.
///
/// An AppKit menu runs an event loop of its own while it shows, and the main
/// run loop runs the test inside that loop, so each menu a test opens
/// closes before the test ends: the screen closes it before it runs a row's
/// action, as a click on the row does, and a test that chooses nothing from
/// a menu closes it (`HostedScreen.closeMenu`). XCTest waits for a test to
/// end below the menu's loop, so a menu left open holds the test until
/// AppKit ends the menu on its own, seconds later.
///
/// A menu tracks the mouse and keys through the Mac's key focus, which a Mac
/// window test on the same Mac takes for its own window during its turn in
/// the foreground. The menu would then never begin tracking, so a test opens
/// each menu in a foreground turn of its own (`opening`), which lasts until
/// AppKit has ended tracking every menu. The rest of an iPhone test needs no
/// turn: the iPhone app never becomes the Mac's active app, and its scene
/// stays active while other apps take the foreground.
@MainActor
@Observable
final class MacAppKit {
    /// The menus AppKit tracks now, in the order it began tracking them.
    private var trackedMenus: [NSObject] = []
    /// The bundle's foreground session, from which each menu takes its turn.
    @ObservationIgnored
    private let foreground: HostForeground
    /// Whether the test holds a turn in the foreground for its menus.
    @ObservationIgnored
    private var holdsTurn = false
    @ObservationIgnored
    private var observers: [NSObjectProtocol] = []

    init(foreground: HostForeground) {
        self.foreground = foreground
        observers = [
            observeMenu("NSMenuDidBeginTrackingNotification") { observer, menu in
                if !observer.holdsTurn {
                    XCTFail(
                        "AppKit began tracking a menu that the test opened outside a "
                            + "foreground turn: open a menu with `HostedScreen.tap` on its "
                            + "button."
                    )
                }
                observer.trackedMenus.append(menu)
            },
            observeMenu("NSMenuDidEndTrackingNotification") { observer, menu in
                observer.trackedMenus.removeAll { $0 === menu }
            },
        ]
    }

    private func observeMenu(
        _ name: String,
        change: @escaping @MainActor (MacAppKit, NSObject) -> Void
    ) -> NSObjectProtocol {
        NotificationCenter.default.addObserver(
            forName: Notification.Name(name),
            object: nil,
            queue: nil
        ) {
            [weak self] note in
            nonisolated(unsafe) let object = note.object as? NSObject
            // AppKit tracks menus and posts these notifications on the main thread.
            MainActor.assumeIsolated {
                guard let self else { return }
                guard let object, Self.object(object, isA: "NSMenu") else {
                    XCTFail("AppKit posted \(name) without a menu")
                    return
                }
                change(self, object)
            }
        }
    }

    isolated deinit {
        for observer in observers { NotificationCenter.default.removeObserver(observer) }
    }

    /// The text and buttons of AppKit alerts and the rows of the menu AppKit
    /// is tracking.
    func elements(menus: [UIContextMenuInteraction]) -> [NSObject] {
        let alerts = MacAlertElement.shown()
        return alerts.isEmpty && !trackedMenus.isEmpty ? MacMenuRow.rows(of: menus) : alerts
    }

    /// Closes the menu that UIKit shows, once AppKit tracks it: AppKit
    /// begins tracking a menu a turn of the main run loop after UIKit shows
    /// its rows.
    func closeShownMenu() async throws {
        try await waitForMenuTracking()
        try await closeMenus()
        // AppKit posts the end of tracking before leaving the menu's run loop.
        let returned = Wake()
        RunLoop.main.perform(inModes: [.default]) { returned.fire() }
        try await returned.fired(
            before: ContinuousClock.now.advanced(by: HangGuard.duration),
            file: #filePath,
            line: #line
        )
    }

    /// Returns once AppKit tracks a menu. When it never does, the failure
    /// says what `opener` names and what AppKit and UIKit showed then, since
    /// a menu that never begins tracking leaves nothing else to read.
    func waitForMenuTracking(
        after opener: String = "the test's menu",
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        do {
            try await Wait.until(file: file, line: line) { !self.trackedMenus.isEmpty }
        }
        catch let timedOut as Wait.TimedOut {
            XCTFail(
                "AppKit began tracking no menu after \(opener) opened one; "
                    + Self.shownState(),
                file: file,
                line: line
            )
            throw timedOut
        }
    }

    /// Takes a turn in the foreground, runs `open`, which opens a menu, and
    /// returns once AppKit tracks the menu. The turn lasts until AppKit has
    /// ended tracking every menu (`closeMenus`).
    func opening(
        _ opener: String,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ open: () throws -> Void
    ) async throws {
        if !holdsTurn {
            try await foreground.acquire()
            holdsTurn = true
        }
        try open()
        try await waitForMenuTracking(after: opener, file: file, line: line)
    }

    /// Whether AppKit's application is active, its windows that show, with
    /// the key, main and modal ones marked, and each UIKit scene's
    /// activation state.
    private static func shownState() -> String {
        let app = application
        let active: Bool = value("active", of: app)
        let key: NSObject? = optionalValue("keyWindow", of: app)
        let main: NSObject? = optionalValue("mainWindow", of: app)
        let modal: NSObject? = optionalValue("modalWindow", of: app)
        let windows: [NSObject] = value("windows", of: app)
        let shown = windows.filter { value("visible", of: $0) }
            .map { window in
                let marks = [(key, "key"), (main, "main"), (modal, "modal")]
                    .filter { $0.0 === window }.map(\.1)
                let name = String(describing: type(of: window))
                return marks.isEmpty ? name : "\(name) (\(marks.joined(separator: ", ")))"
            }
        let scenes = UIApplication.shared.connectedScenes.map { scene in
            switch scene.activationState {
            case .foregroundActive: "active"
            case .foregroundInactive: "inactive"
            case .background: "background"
            case .unattached: "unattached"
            @unknown default: "unknown"
            }
        }
        return "AppKit's application is active: \(active); its windows that show: "
            + "\(shown); UIKit's scenes: \(scenes)"
    }

    /// Closes every menu AppKit tracks, at once, with no animation, and
    /// returns once AppKit has ended tracking them and the test's turn in
    /// the foreground has ended.
    func closeMenus() async throws {
        for menu in trackedMenus {
            _ = menu.perform(NSSelectorFromString("cancelTrackingWithoutAnimation"))
        }
        do {
            try await Wait.until { self.trackedMenus.isEmpty }
        }
        catch {
            try await endTurn()
            throw error
        }
        try await endTurn()
    }

    private func endTurn() async throws {
        guard holdsTurn else { return }
        holdsTurn = false
        try await foreground.release()
    }

    /// NSApplication's shared application.
    static var application: NSObject {
        guard let type = NSClassFromString("NSApplication") as? NSObject.Type,
            let shared = type.perform(NSSelectorFromString("sharedApplication"))?
                .takeUnretainedValue() as? NSObject
        else {
            preconditionFailure("the iPhone app on a Mac runs in AppKit's application")
        }
        return shared
    }

    /// The value of `object`'s AppKit property `key`, which AppKit declares
    /// of type `Value`.
    static func value<Value>(_ key: String, of object: NSObject) -> Value {
        guard let value = object.value(forKey: key) as? Value else {
            preconditionFailure("AppKit's \(type(of: object)) has a \(key) of type \(Value.self)")
        }
        return value
    }

    /// The value of `object`'s AppKit property `key`, which AppKit declares
    /// as an optional `Value`: nil when AppKit has none.
    static func optionalValue<Value>(_ key: String, of object: NSObject) -> Value? {
        guard let found = object.value(forKey: key) else { return nil }
        guard let value = found as? Value else {
            preconditionFailure("AppKit's \(type(of: object)) has a \(key) of type \(Value.self)")
        }
        return value
    }

    /// Whether `object` is an instance of AppKit's class `name`.
    static func object(_ object: NSObject, isA name: String) -> Bool {
        guard let type = NSClassFromString(name) else {
            preconditionFailure("AppKit declares \(name)")
        }
        return object.isKind(of: type)
    }
}
