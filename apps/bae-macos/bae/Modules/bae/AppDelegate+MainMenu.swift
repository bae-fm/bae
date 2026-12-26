import AppKit
import BaeKit
import WelcomeScreen

/// The main menu's commands that act on the app rather than on the library
/// the primary window shows. The delegate is at the end of every responder
/// chain, so these are enabled whichever window is key. An inert host, such
/// as the shots app or the test host, builds no application services, so the
/// commands that read them are disabled there, and a key press such as Cmd+,
/// reaches none of them.
extension AppDelegate: NSMenuItemValidation {
    func validateMenuItem(_ menuItem: NSMenuItem) -> Bool {
        switch menuItem.action {
        case #selector(checkForUpdates(_:)):
            guard let applicationServices else { return false }
            return applicationServices.checkForUpdatesViewModel
                .canCheckForUpdates
        case #selector(showSettingsWindow(_:)):
            return applicationServices != nil
        case #selector(newLibrary(_:)), #selector(scanCode(_:)),
            #selector(enterCode(_:)):
            // Off while a step that adds a library shows, which these would
            // discard.
            return !showsAddLibraryStep
        case #selector(restorePlaybackOnLaunch(_:)):
            menuItem.state =
                restorePreferences.restoresPlaybackOnLaunch ? .on : .off
            return true
        default:
            return true
        }
    }

    @objc
    func checkForUpdates(_: Any?) {
        requiredApplicationServices.checkForUpdatesViewModel.checkForUpdates()
    }

    @objc
    func newLibrary(_: Any?) {
        presentWelcome(mode: .choose)
    }

    @objc
    func scanCode(_: Any?) {
        presentWelcome(mode: .code(scanning: true))
    }

    @objc
    func enterCode(_: Any?) {
        presentWelcome(mode: .code(scanning: false))
    }

    @objc
    func openListedLibrary(_ sender: NSMenuItem) {
        guard let libraryId = sender.representedObject as? String else {
            preconditionFailure("an Open Library item holds its library's id")
        }
        openLocalLibrary(id: libraryId)
    }

    /// Sets the opposite of what the item showed when its menu opened, in
    /// the device-local default the Playback settings pane writes.
    @objc
    func restorePlaybackOnLaunch(_ sender: NSMenuItem) {
        restorePreferences.restoresPlaybackOnLaunch = sender.state != .on
    }
}

extension UserDefaults {
    /// Whether opening a library restores the playback it was left with.
    var restoresPlaybackOnLaunch: Bool {
        get { bool(forKey: "persistPlayback") }
        set { set(newValue, forKey: "persistPlayback") }
    }
}

extension AppDelegate {
    // MARK: - Adding a library

    /// Whether the welcome that shows is at a step that adds a library.
    var showsAddLibraryStep: Bool {
        switch (hasShell ? addLibrarySheet : firstScreenStep)?.mode {
        case nil, .choose?: false
        default: true
        }
    }

    /// Shows the welcome at `mode`, in the primary window, which opens if the
    /// person closed it.
    func presentWelcome(mode: WelcomeView.Mode) {
        if !hasShell {
            firstScreenStep.mode = mode
            screen = .home
        }
        else if let addLibrarySheet {
            addLibrarySheet.mode = mode
        }
        else {
            addLibrarySheet = WelcomeStep(mode: mode)
        }
        showMainWindow()
    }
}
