import AppKit
import Testing

@testable import ShotsHarness

/// The system's save and folder panels, which a test reads and cancels.
@MainActor
enum SystemPanel {
    /// What a panel showed when the test cancelled it.
    struct Shown {
        let name: String
        let prompt: String
        let hasAccessory: Bool

        @MainActor
        fileprivate init(_ panel: NSSavePanel) {
            name = panel.nameFieldStringValue
            prompt = panel.prompt
            hasAccessory = panel.accessoryView != nil
        }
    }

    /// Cancels the panel the app shows beside its windows, once it shows one.
    static func cancel() async throws -> Shown {
        func panel() -> NSSavePanel? {
            NSApp.windows.lazy.compactMap { $0 as? NSSavePanel }
                .first(where: \.isVisible)
        }
        try await Wait.until("a system panel to show") { panel() != nil }
        let found = try #require(panel())
        let shown = Shown(found)
        found.cancel(nil)
        try await Wait.until("the system panel to close") { panel() == nil }
        return shown
    }

    /// A panel that runs modally, and so holds the code that shows it until
    /// it closes.
    @MainActor
    final class Modal {
        fileprivate(set) var shown: Shown?
    }

    /// Cancels the next panel that runs modally, from inside its own run of
    /// the loop.
    static func cancelModal() -> Modal {
        let modal = Modal()
        // Called each time the modal panel's loop is about to wait, which it
        // does once it has handled what showed the panel.
        let observer = CFRunLoopObserverCreateWithHandler(
            nil,
            CFRunLoopActivity.beforeWaiting.rawValue,
            true,
            0
        ) { observer, _ in
            MainActor.assumeIsolated {
                guard let panel = NSApp.modalWindow as? NSSavePanel,
                    panel.isVisible
                else { return }
                CFRunLoopObserverInvalidate(observer)
                modal.shown = Shown(panel)
                panel.cancel(nil)
            }
        }
        CFRunLoopAddObserver(
            CFRunLoopGetMain(),
            observer,
            CFRunLoopMode(RunLoop.Mode.modalPanel.rawValue as CFString)
        )
        return modal
    }
}
