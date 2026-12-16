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
@MainActor
@Observable
final class MacAppKit {
    /// The menus AppKit tracks now, in the order it began tracking them.
    private var trackedMenus: [NSObject] = []
    @ObservationIgnored
    private var observers: [NSObjectProtocol] = []

    init() {
        observers = [
            observeMenu("NSMenuDidBeginTrackingNotification") { observer, menu in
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

    func waitForMenuTracking() async throws {
        try await Wait.until { !self.trackedMenus.isEmpty }
    }

    /// Closes every menu AppKit tracks, at once, with no animation, and
    /// returns once AppKit has ended tracking them.
    func closeMenus() async throws {
        for menu in trackedMenus {
            _ = menu.perform(NSSelectorFromString("cancelTrackingWithoutAnimation"))
        }
        try await Wait.until { self.trackedMenus.isEmpty }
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

    /// Whether `object` is an instance of AppKit's class `name`.
    static func object(_ object: NSObject, isA name: String) -> Bool {
        guard let type = NSClassFromString(name) else {
            preconditionFailure("AppKit declares \(name)")
        }
        return object.isKind(of: type)
    }
}
