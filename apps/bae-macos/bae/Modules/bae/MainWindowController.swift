import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import MacComponents
import MacServices
import SwiftUI
import os.log

private let mainWindowLogger = Logger.bae("MainWindowController")

/// The primary window, and the main menu's commands for the library it shows.
///
/// The window's controller is in its responder chain while the window is key
/// or main, so these commands reach it, and are enabled, only then: the
/// window whose library they act on is the one the person is using. Each is
/// enabled from what its library holds when AppKit asks, as the menu opens
/// or its key equivalent is pressed.
@MainActor
final class MainWindowController: HostingWindowController, NSMenuItemValidation
{
    /// The app session that handles File menu commands for its library.
    private unowned let appDelegate: AppDelegate?
    /// The open library's services while the window shows it.
    private let library: @MainActor () -> MainAppMenuTarget?
    private let libraryIsVisible: @MainActor () -> Bool
    /// View ▸ Search's requests, which the title bar's field takes focus on.
    private let searchFocusRequests: PassthroughSubject<Void, Never>
    /// Applies each change of the size limits that the content sends.
    private var limitsSubscription: AnyCancellable?

    init(
        appDelegate: AppDelegate?,
        library: @escaping @MainActor () -> MainAppMenuTarget?,
        libraryIsVisible: @escaping @MainActor () -> Bool,
        searchFocusRequests: PassthroughSubject<Void, Never>,
        limits: MainWindowLimits,
        content: ModalHosted<some View>,
        onClose: @escaping () -> Void
    ) {
        self.appDelegate = appDelegate
        self.library = library
        self.libraryIsVisible = libraryIsVisible
        self.searchFocusRequests = searchFocusRequests
        super
            .init(
                content: content,
                contentSize: limits.openingSize,
                // The window takes its limits from what it shows.
                sizing: [],
                bridging: [],
                onClose: onClose
            )
        guard let window else {
            preconditionFailure("the primary window controller has its window")
        }
        window.configureAsMainWindow(limits: limits)
    }

    private var target: MainAppMenuTarget? {
        library()
    }

    private func requireTarget() -> MainAppMenuTarget {
        guard let target else {
            preconditionFailure("Library command invoked without its library")
        }
        return target
    }

    private func requireAppDelegate() -> AppDelegate {
        guard let appDelegate else {
            preconditionFailure(
                "Session command invoked without an app session"
            )
        }
        return appDelegate
    }

    // MARK: - Validation

    func validateMenuItem(_ menuItem: NSMenuItem) -> Bool {
        if let checked = isChecked(menuItem) {
            menuItem.state = checked ? .on : .off
        }
        return isEnabled(menuItem)
    }

    /// Whether a checkmarked item shows its checkmark; nil for an item that
    /// has none.
    private func isChecked(_ item: NSMenuItem) -> Bool? {
        switch item.action {
        case #selector(chooseLibraryBrowserMode(_:)):
            target?.uiStore.libraryBrowserMode
                == LibraryBrowserMode.allCases[item.tag]
        case #selector(fullWidthLibrary(_:)):
            target?.configStore.config.libraryFullWidth == true
        case #selector(chooseRepeatMode(_:)):
            target?.playbackStore.settings?.repeatMode
                == repeatModeChoice(item).mode
        case #selector(pauseBetweenSides(_:)):
            target?.configStore.config.pauseBetweenSides == true
        default:
            nil
        }
    }

    private func isEnabled(_ item: NSMenuItem) -> Bool {
        guard let target else { return false }
        switch item.action {
        case #selector(renameLibrary(_:)):
            return appDelegate != nil && target.membershipStore.selfIsAdmin
        case #selector(previousLibrary(_:)), #selector(nextLibrary(_:)),
            #selector(syncNow(_:)), #selector(revealLibraryInFinder(_:)),
            #selector(copyLibraryId(_:)), #selector(closeLibrary(_:)):
            return appDelegate != nil
        case #selector(focusSearch(_:)):
            return libraryIsVisible()
        case #selector(goToNowPlaying(_:)):
            return nowPlayingNavigation(target).isEnabled
        case #selector(mute(_:)), #selector(cycleRepeatMode(_:)):
            // Both go from the current value, unknown until core says it.
            return target.playbackStore.settings != nil
        case #selector(shuffleLibrary(_:)):
            // Core has not yet said whether the library has a track to
            // shuffle.
            return target.libraryBrowseSession.canShuffle ?? false
        default:
            return true
        }
    }

    // MARK: - File

    @objc
    func previousLibrary(_: Any?) {
        requireAppDelegate().switchLibrary(byOffset: -1)
    }

    @objc
    func nextLibrary(_: Any?) {
        requireAppDelegate().switchLibrary(byOffset: 1)
    }

    @objc
    func importFolder(_: Any?) {
        requireTarget().uiStore.setImportFolderPickerPresented(true)
    }

    @objc
    func renameLibrary(_: Any?) {
        requireAppDelegate().presentRenameLibrary()
    }

    @objc
    func syncNow(_: Any?) {
        requireAppDelegate().syncNow()
    }

    @objc
    func revealLibraryInFinder(_: Any?) {
        requireAppDelegate().revealLibraryInFinder()
    }

    @objc
    func copyLibraryId(_: Any?) {
        requireAppDelegate().copyLibraryId()
    }

    @objc
    func closeLibrary(_: Any?) {
        requireAppDelegate().closeLibrary()
    }

    // MARK: - View

    @objc
    func showLibrarySection(_: Any?) {
        requireTarget().uiStore.navigateToLibraryRoot()
    }

    @objc
    func showImportSection(_: Any?) {
        requireTarget().uiStore.navigateToImport()
    }

    @objc
    func chooseLibraryBrowserMode(_ sender: NSMenuItem) {
        let uiStore = requireTarget().uiStore
        uiStore.navigateToLibraryRoot()
        uiStore.setLibraryBrowserMode(LibraryBrowserMode.allCases[sender.tag])
    }

    /// Sets the opposite of what the item showed when its menu opened.
    @objc
    func fullWidthLibrary(_ sender: NSMenuItem) {
        let target = requireTarget()
        let enabled = sender.state != .on
        Task {
            do {
                try await target.library.setLibraryFullWidth(enabled)
            }
            catch {
                target.uiStore.showError(error)
            }
        }
    }

    @objc
    func focusSearch(_: Any?) {
        searchFocusRequests.send()
    }

    /// The item shows whether a track was playing when its menu opened;
    /// playback may have stopped by the time it is chosen.
    @objc
    func goToNowPlaying(_: Any?) {
        let navigation = nowPlayingNavigation(requireTarget())
        guard navigation.isEnabled else {
            mainWindowLogger.info(
                "Go to Now Playing chosen after playback stopped; nothing to go to"
            )
            return
        }
        navigation.perform()
    }

    @objc
    func toggleQueue(_: Any?) {
        requireTarget().uiStore.toggleSidePane()
    }

    // MARK: - Playback

    @objc
    func playPause(_: Any?) {
        let target = requireTarget()
        target.playback.playPause(for: target.playbackStore.nowPlaying)
    }

    @objc
    func nextTrack(_: Any?) {
        requireTarget().playback.nextTrack()
    }

    @objc
    func previousTrack(_: Any?) {
        requireTarget().playback.previousTrack()
    }

    @objc
    func mute(_: Any?) {
        let target = requireTarget()
        target.playback.setMuted(!requireSettings(target).isMuted)
    }

    @objc
    func cycleRepeatMode(_: Any?) {
        let target = requireTarget()
        target.playback.setRepeatMode(
            bridgeNextRepeatMode(mode: requireSettings(target).repeatMode)
        )
    }

    /// How playback is set, which the items that go from it are enabled only
    /// once core has said.
    private func requireSettings(_ target: MainAppMenuTarget)
        -> PlaybackSettings
    {
        guard let settings = target.playbackStore.settings else {
            preconditionFailure(
                "A playback setting command ran before core said them"
            )
        }
        return settings
    }

    @objc
    func chooseRepeatMode(_ sender: NSMenuItem) {
        requireTarget().playback.setRepeatMode(repeatModeChoice(sender).mode)
    }

    /// Sets the opposite of what the item showed when its menu opened, as
    /// the Playback settings pane's toggle writes it.
    @objc
    func pauseBetweenSides(_ sender: NSMenuItem) {
        let target = requireTarget()
        let enabled = sender.state != .on
        Task {
            do {
                try await target.playback.setPauseBetweenSides(enabled)
            }
            catch {
                target.uiStore.showError(error)
            }
        }
    }

    @objc
    func shuffleLibrary(_: Any?) {
        requireTarget().playback.playLibraryShuffled()
    }

    // MARK: - Helpers

    private func nowPlayingNavigation(
        _ target: MainAppMenuTarget
    ) -> NowPlayingNavigationAction {
        NowPlayingNavigationAction(
            playbackStore: target.playbackStore,
            uiStore: target.uiStore,
            bugReporter: target.bugReports
        )
    }

    private func repeatModeChoice(_ item: NSMenuItem) -> RepeatModeChoice {
        guard let choice = RepeatModeChoice(rawValue: item.tag) else {
            preconditionFailure("a Repeat item's tag names a repeat mode")
        }
        return choice
    }
}

extension MainWindowController {
    convenience init(
        appDelegate: AppDelegate,
        library: @escaping @MainActor () -> MainAppMenuTarget?,
        motionRecorder: MotionRecorderHandle? = nil,
        filePanels: any FilePanelPresenter = SystemFilePanels(),
        clockNow: Date? = nil,
        allowsAnimations: Bool = true,
        onClose: @escaping () -> Void
    ) {
        let searchFocusRequests = PassthroughSubject<Void, Never>()
        let limitChanges = PassthroughSubject<MainWindowLimits, Never>()
        self.init(
            appDelegate: appDelegate,
            library: library,
            libraryIsVisible: { [unowned appDelegate] in
                if case .home = appDelegate.screen { return true }
                return false
            },
            searchFocusRequests: searchFocusRequests,
            limits: MainWindowRoot.windowLimits(of: appDelegate),
            content: MainWindowRoot(
                appDelegate: appDelegate,
                searchFocusRequests: searchFocusRequests,
                showLimits: { limitChanges.send($0) }
            )
            .environment(\.clockNow, clockNow)
            .transaction {
                if !allowsAnimations {
                    $0.animation = nil
                    $0.disablesAnimations = true
                }
            }
            .mainWindowShell(
                motionRecorder: motionRecorder,
                filePanels: filePanels,
                modalWindows: appDelegate.modalWindows
            ),
            onClose: onClose
        )
        limitsSubscription = limitChanges.sink { [unowned self] limits in
            apply(limits)
        }
    }

    /// Gives the window the size limits of what its content shows.
    private func apply(_ limits: MainWindowLimits) {
        guard let window else {
            preconditionFailure("the primary window controller has its window")
        }
        limits.apply(to: window)
    }
}
