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
    /// The window's file panels, which its views and its menu commands use.
    private let filePanels: any FilePanelPresenter

    /// The primary window over `appDelegate`'s session. Its root view is
    /// `root` applied to the window's own root view, which a test gives a
    /// fixed clock and no animation.
    init(
        appDelegate: AppDelegate,
        library: @escaping @MainActor () -> MainAppMenuTarget?,
        motionRecorder: MotionRecorderHandle? = nil,
        filePanels: any FilePanelPresenter = SystemFilePanels(),
        root: (MainWindowRoot) -> some View,
        onClose: @escaping () -> Void
    ) {
        self.appDelegate = appDelegate
        self.filePanels = filePanels
        let searchFocusRequests = SearchFocusRequests()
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
                content: root(
                    MainWindowRoot(
                        appDelegate: appDelegate,
                        searchFocusRequests: searchFocusRequests,
                        showLimits: { limitChanges.send($0) }
                    )
                )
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

    /// The primary window over `appDelegate`'s session.
    convenience init(
        appDelegate: AppDelegate,
        library: @escaping @MainActor () -> MainAppMenuTarget?,
        motionRecorder: MotionRecorderHandle? = nil,
        filePanels: any FilePanelPresenter = SystemFilePanels(),
        onClose: @escaping () -> Void
    ) {
        self.init(
            appDelegate: appDelegate,
            library: library,
            motionRecorder: motionRecorder,
            filePanels: filePanels,
            root: { $0 },
            onClose: onClose
        )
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
        guard let service = appDelegate.appService else {
            preconditionFailure("Rename Library is disabled without a library")
        }
        appDelegate.libraryRename.present(over: service)
    }

    @objc
    func syncNow(_: Any?) {
        appDelegate.syncNow()
    }

    @objc
    func revealLibraryInFinder(_: Any?) {
        appDelegate.revealLibraryInFinder(through: filePanels)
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
