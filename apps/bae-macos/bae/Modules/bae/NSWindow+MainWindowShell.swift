import AppKit
import MacServices

extension NSWindow {
    /// Sets up the primary window: the title bar shows only the window
    /// buttons, the window takes `limits` and has no title (AppKit's default
    /// is "Untitled"), and the error alert finds it as the main window.
    func configureAsMainWindow(limits: MainWindowLimits) {
        showOnlyWindowButtons()
        limits.apply(to: self)
        title = ""
        identifier = ErrorAlertWindow.main.identifier
    }
}
