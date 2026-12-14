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
        let timer = Timer(timeInterval: 0.01, repeats: true) { timer in
            let cancelled = MainActor.assumeIsolated {
                guard let panel = NSApp.modalWindow as? NSSavePanel,
                    panel.isVisible
                else { return false }
                modal.shown = Shown(panel)
                panel.cancel(nil)
                return true
            }
            if cancelled { timer.invalidate() }
        }
        RunLoop.main.add(timer, forMode: .modalPanel)
        return modal
    }
}
