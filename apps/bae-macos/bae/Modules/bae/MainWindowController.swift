import AppKit
import BaeKit
import BaeKitViews
import Combine
import MacComponents
import SwiftUI

/// The primary window: the library window that the app session opens, with
/// the File menu's commands for that session, which switch, rename, sync,
/// reveal, copy and close the library it shows.
@MainActor
final class MainWindowController: LibraryWindowController {
    /// The app session that handles the File menu's commands for its library.
    private unowned let appDelegate: AppDelegate
    /// Applies each change of the size limits that the content sends.
    private var limitsSubscription: AnyCancellable?

    /// The primary window over `appDelegate`'s session.
    init(
        appDelegate: AppDelegate,
        library: @escaping @MainActor () -> MainAppMenuTarget?,
        motionRecorder: MotionRecorderHandle? = nil,
        filePanels: any FilePanelPresenter = SystemFilePanels(),
        clockNow: Date? = nil,
        allowsAnimations: Bool = true,
        onClose: @escaping () -> Void
    ) {
        self.appDelegate = appDelegate
        let searchFocusRequests = PassthroughSubject<Void, Never>()
        let limitChanges = PassthroughSubject<MainWindowLimits, Never>()
        super
            .init(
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

    // MARK: - Validation

    override func isEnabled(
        _ item: NSMenuItem,
        for target: MainAppMenuTarget
    ) -> Bool {
        switch item.action {
        case #selector(renameLibrary(_:)):
            target.membershipStore.selfIsAdmin
        default:
            super.isEnabled(item, for: target)
        }
    }

    // MARK: - File

    @objc
    func previousLibrary(_: Any?) {
        appDelegate.switchLibrary(byOffset: -1)
    }

    @objc
    func nextLibrary(_: Any?) {
        appDelegate.switchLibrary(byOffset: 1)
    }

    @objc
    func renameLibrary(_: Any?) {
        appDelegate.presentRenameLibrary()
    }

    @objc
    func syncNow(_: Any?) {
        appDelegate.syncNow()
    }

    @objc
    func revealLibraryInFinder(_: Any?) {
        appDelegate.revealLibraryInFinder()
    }

    @objc
    func copyLibraryId(_: Any?) {
        appDelegate.copyLibraryId()
    }

    @objc
    func closeLibrary(_: Any?) {
        appDelegate.closeLibrary()
    }
}
