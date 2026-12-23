import AppKit
import BaeKit
import OSLog
import SwiftUI

private let logger = Logger.bae("AppErrorAlert")

/// The windows that can host the app's shared error alert. The app opens one
/// window of each kind.
public enum ErrorAlertWindow: String {
    case main = "bae.main-window"
    case settings = "bae.settings-window"
    case storageManager = "bae.storage-manager-window"

    public var identifier: NSUserInterfaceItemIdentifier {
        NSUserInterfaceItemIdentifier(rawValue)
    }

    @MainActor
    public static func frontmost() -> Self? {
        // The window getters hand back autoreleased windows, and a caller
        // with no pool of its own would keep them alive for its whole run.
        return autoreleasepool {
            // A sheet or alert can be key. Its window owns the shared error;
            // an alert shows as a sheet on whichever sheet or alert is open.
            var key = NSApp.keyWindow
            while let window = key {
                if let host = host(of: window) { return host }
                key = window.sheetParent ?? window.parent
            }
            return NSApp.orderedWindows.lazy
                .filter { $0.isVisible && !$0.isMiniaturized }
                .compactMap { host(of: $0) }.first
        }
    }

    @MainActor
    private static func host(of window: NSWindow) -> Self? {
        window.identifier.flatMap { Self(rawValue: $0.rawValue) }
    }

    /// Whether a window of this kind is on screen or minimised.
    @MainActor
    fileprivate var isOpen: Bool {
        autoreleasepool {
            NSApp.windows.contains {
                Self.host(of: $0) == self
                    && ($0.isVisible || $0.isMiniaturized)
            }
        }
    }
}

public struct WindowError: Identifiable {
    public let id = UUID()
    public let error: DisplayError
    /// The alert's title, which says what failed when the window the alert
    /// is in doesn't: "Error" when none.
    public var title: String?
    var window: ErrorAlertWindow?
}

/// The app's error alert: the errors the person hasn't dismissed, oldest
/// first, of which it shows the first. It lasts as long as the app, and each
/// library's `UiStore` writes the same one, so a failure that arrives after its
/// library closed still shows.
@Observable
final class AppErrorAlert: @unchecked Sendable {
    let group = UUID()
    @MainActor
    private(set) var errors: [WindowError] = []

    nonisolated init() {}

    /// Shows `error` once the person has dismissed the errors reported before
    /// it. An error whose title and words match one of those adds nothing.
    @MainActor
    func report(_ error: WindowError) {
        guard
            !errors.contains(where: {
                $0.error == error.error && $0.title == error.title
            })
        else {
            logger.info(
                "An error alert already says this: \(error.error.line)"
            )
            return
        }
        errors.append(error)
        // With no error ahead of it, this one's turn is now.
        if errors.count == 1 { moveFirstOffClosedWindow() }
    }

    /// The error `window`'s alert shows now.
    @MainActor
    func shown(in window: ErrorAlertWindow) -> WindowError? {
        guard let first = errors.first, first.window == window else {
            return nil
        }
        return first
    }

    /// Gives a window to the error to show when it arrived with every window
    /// closed.
    @MainActor
    func placePending() {
        guard let first = errors.first, first.window == nil,
            let window = ErrorAlertWindow.frontmost()
        else { return }
        errors[0].window = window
    }

    /// Ends the alert of the error with `id`, and shows the next one waiting.
    @MainActor
    func dismiss(_ id: UUID) {
        guard errors.first?.id == id else { return }
        errors.removeFirst()
        moveFirstOffClosedWindow()
    }

    /// Run as an error's turn comes: when its window isn't open, it moves to
    /// the frontmost window, and while no window is open it waits for one.
    @MainActor
    private func moveFirstOffClosedWindow() {
        guard let first = errors.first, first.window?.isOpen != true else {
            return
        }
        errors[0].window = ErrorAlertWindow.frontmost()
    }
}
