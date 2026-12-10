import UIKit
import XCTest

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
    /// Whether the screen closes the menus AppKit tracks now.
    @ObservationIgnored
    private var closing = false
    /// How many menus ended with no close of the screen's: menus a test left
    /// open.
    @ObservationIgnored
    private(set) var menusLeftOpen = 0
    @ObservationIgnored
    private var observers: [NSObjectProtocol] = []

    init() {
        let center = NotificationCenter.default
        // AppKit tracks menus, and posts these notifications, on the main
        // thread.
        observers = [
            center.addObserver(
                forName: Notification.Name("NSMenuDidBeginTrackingNotification"),
                object: nil,
                queue: nil
            ) { [weak self] note in
                nonisolated(unsafe) let menu = note.object as? NSObject
                MainActor.assumeIsolated {
                    guard let self, let menu else { return }
                    self.trackedMenus.append(menu)
                }
            },
            center.addObserver(
                forName: Notification.Name("NSMenuDidEndTrackingNotification"),
                object: nil,
                queue: nil
            ) { [weak self] note in
                nonisolated(unsafe) let menu = note.object as? NSObject
                MainActor.assumeIsolated {
                    guard let self else { return }
                    if !self.closing { self.menusLeftOpen += 1 }
                    self.trackedMenus.removeAll { $0 === menu }
                }
            },
        ]
    }

    isolated deinit {
        for observer in observers { NotificationCenter.default.removeObserver(observer) }
    }

    /// The rows of the menu that UIKit shows from `menus`, then the text and
    /// buttons of each alert AppKit shows.
    func elements(menus: [UIContextMenuInteraction]) -> [NSObject] {
        MacMenuRow.rows(of: menus) + MacAlertElement.shown()
    }

    /// Closes the menu that UIKit shows, once AppKit tracks it: AppKit
    /// begins tracking a menu a turn of the main run loop after UIKit shows
    /// its rows.
    func closeShownMenu() async throws {
        try await Wait.until { !self.trackedMenus.isEmpty }
        try await closeMenus()
    }

    /// Closes every menu AppKit tracks, at once, with no animation, and
    /// returns once AppKit has ended tracking them.
    func closeMenus() async throws {
        closing = true
        defer { closing = false }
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
