import AppKit
import BaeKit
import MacServices
import StorageManager
import SwiftUI
import WelcomeScreen

/// The app's windows: the primary one, Settings and the Storage Manager.
/// Each is built when it opens and let go when it closes.
extension AppDelegate {
    /// Show the primary window, building it if it is closed.
    func showMainWindow() {
        let controller =
            mainWindow
            ?? makeMainWindow(self) { [weak self] in
                self?.mainWindow = nil
                self?.firstScreenStep = WelcomeStep()
            }
        mainWindow = controller
        controller.showWindow(nil)
    }

    /// The primary window over `appDelegate`'s session, as the app makes it.
    static func primaryWindow(
        over appDelegate: AppDelegate,
        onClose: @escaping () -> Void
    ) -> MainWindowController {
        MainWindowController(
            appDelegate: appDelegate,
            library: { [unowned appDelegate] in
                appDelegate.appService?.mainAppMenuTarget
            },
            onClose: onClose
        )
    }

    @objc
    func showSettingsWindow(_: Any?) {
        let controller =
            settingsWindow
            ?? makeSettingsWindow(
                framePlacement: framePlacement(
                    named: "Settings",
                    in: .settings
                ),
                root: { $0 }
            )
        settingsWindow = controller
        controller.showWindow(nil)
    }

    /// The Settings window, which lets itself go as it closes. Its content is
    /// `root` applied to the window's own root view, which a test gives what
    /// its views read.
    func makeSettingsWindow(
        framePlacement: WindowFrameAutosave.Opening?,
        root: (SettingsWindowRoot) -> some View
    ) -> HostingWindowController {
        HostingWindowController(
            content: root(
                SettingsWindowRoot(
                    appDelegate: self,
                    checkForUpdatesViewModel: requiredApplicationServices
                        .checkForUpdatesViewModel
                )
            )
            .appAppearance()
            .modalWindows(modalWindows),
            // Fixed at what the content asks for.
            contentSize: nil,
            sizing: [.minSize, .maxSize],
            // The window has no toolbar: its panes sit in the content's own
            // sidebar.
            bridging: [],
            framePlacement: framePlacement,
            configureWindow: { window in
                // The title bar shows only the window buttons, over the
                // sidebar. The title is for the Window menu and VoiceOver.
                window.showOnlyWindowButtons()
                window.title = String(localized: "Settings")
                window.identifier = ErrorAlertWindow.settings.identifier
            },
            onClose: { [weak self] in self?.settingsWindow = nil }
        )
    }

    @objc
    func showStorageManager(_: Any?) {
        let controller =
            storageManagerWindow
            ?? makeStorageManagerWindow(
                framePlacement: framePlacement(
                    named: "Storage Manager",
                    in: .storageManager
                ),
                root: { $0 }
            )
        storageManagerWindow = controller
        controller.showWindow(nil)
    }

    /// The Storage Manager's window, which lets itself go as it closes. `root`
    /// is as in `makeSettingsWindow`.
    func makeStorageManagerWindow(
        framePlacement: WindowFrameAutosave.Opening?,
        root: (StorageManagerWindowRoot) -> some View
    ) -> HostingWindowController {
        HostingWindowController(
            content: root(StorageManagerWindowRoot(appDelegate: self))
                .themedWindowTitleBar()
                .appAppearance()
                .modalWindows(modalWindows),
            contentSize: CGSize(width: 1100, height: 660),
            sizing: .minSize,
            bridging: StorageManagerWindowFrame.bridging,
            framePlacement: framePlacement,
            configureWindow: {
                StorageManagerWindowFrame.configure($0)
                $0.identifier = ErrorAlertWindow.storageManager.identifier
            },
            onClose: { [weak self] in self?.storageManagerWindow = nil }
        )
    }

    private func framePlacement(
        named name: String,
        in window: ErrorAlertWindow
    )
        -> WindowFrameAutosave.Opening
    {
        #if DEBUG
            let preferredScreen =
                AppRuntime.screenForUITesting(
                    environment: ProcessInfo.processInfo.environment,
                    screens: NSScreen.screens
                ) ?? mainWindow?.window?.screen
        #else
            let preferredScreen = mainWindow?.window?.screen
        #endif
        return WindowFrameAutosave.Opening(
            autosave: .init(
                name: name,
                defaults: .standard,
                bugReporter: bugReports,
                showError: { [weak self] error in
                    // Placement happens before AppKit shows the new window.
                    Task { @MainActor in
                        self?.uiStore.showError(error, in: window)
                    }
                }
            ),
            preferredScreen: preferredScreen,
            screens: NSScreen.screens
        )
    }
}
