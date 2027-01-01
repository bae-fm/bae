import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI

@testable import IosComponents
@testable import IosWelcome
@testable import ShotsHarness

/// This iPhone as a welcome scene stages it: the libraries it lists, the
/// restore codes saved in iCloud Keychain, an unfinished join it can't read,
/// what counting a library's unsent changes answers, and how a library
/// stands when its details read it. It serves the reads
/// the welcome makes as it shows, and starts no restore, join or removal of
/// its own. A scene builds its screen with `stage`, which is drawn once the
/// read tasks of the screen's views have ended.
@MainActor
final class ShotWelcome {
    /// The read tasks of the screen's views that have yet to end. A task
    /// ends once the screen has what it read, which is later than the answer.
    private let pending = WindowPendingWork()
    /// The removals' counts and removals that run.
    private let removing = UnansweredCount()

    /// The libraries on this iPhone.
    let libraries: [BridgeLibrary]
    /// The restore codes saved in iCloud Keychain.
    let savedCodes: [BridgeSavedRestoreEntry]
    /// The library whose unfinished join the listing of joins fails on, as
    /// unreadable.
    let unreadableInstallation: String?
    /// What counting a library's unsent changes answers before removing it:
    /// whether it holds some, or why the count failed.
    let unsent: Result<Bool, BridgeError>
    /// How a library stands when its details read it.
    let standing: BridgeLibraryStanding

    private(set) lazy var setup = makeSetup()
    private(set) lazy var removals = makeRemovals(removingAt: nil)
    let bugReports = BugReports(CoreBugReporter())

    init(
        libraries: [BridgeLibrary] = BoardWelcome.libraries,
        savedCodes: [BridgeSavedRestoreEntry] = [],
        unreadableInstallation: String? = nil,
        unsent: Result<Bool, BridgeError> = .success(false),
        standing: BridgeLibraryStanding? = nil
    ) {
        self.libraries = libraries
        self.savedCodes = savedCodes
        self.unreadableInstallation = unreadableInstallation
        self.unsent = unsent
        self.standing = standing ?? BoardWelcome.standing(unsent: false)
    }

    /// `screen` drawn as the app's window draws it, over the screen's
    /// colour, with what the welcome reads; drawn once the read tasks of its
    /// views have ended and `isDrawn` holds.
    func stage(
        _ screen: some View,
        isDrawn: @escaping @MainActor (UIView) -> Bool = { _ in true }
    ) -> ShotStage {
        ShotStage(
            screen
                .background(Theme.background)
                .environment(setup)
                .environment(removals)
                .environment(bugReports)
                .environment(WelcomeListings())
                .environment(\.windowPendingWork, pending),
            isDrawn: { [pending] in pending.isIdle && isDrawn($0) }
        )
    }

    /// The welcome's first screen, which asks about removing `removalRequest`
    /// as it shows, as it does once the open library closed to be removed.
    func firstScreen(removalRequest: String? = nil) -> ShotStage {
        var request = removalRequest
        return stage(
            WelcomeScreen(
                takeRemovalRequest: {
                    defer { request = nil }
                    return request
                },
                onLibraryReady: { _, _ in },
                onOpen: { _ in },
                onFilesRemain: { _ in },
                findCamera: { nil }
            ),
            // The removal's question, or why its count failed, shows once the
            // count ends. The screen's read task starts the count and does
            // not wait for it.
            isDrawn: { [removing] _ in removalRequest == nil || removing.value == 0 }
        )
    }

    /// The welcome while a code's flow runs over it, with `form` and the
    /// scanner reading from `scanner` when it shows, drawn once `isDrawn`
    /// holds.
    func codeEntry(
        _ form: BootstrapCodeForm,
        scanner: ScannerCamera? = nil,
        isDrawn: @escaping @MainActor (UIView) -> Bool = { _ in true }
    ) -> ShotStage {
        stage(
            IosWelcomeAddCode(form: form, scanner: scanner, onClose: {}) {
                IosWelcomeLibraries(
                    takeRemovalRequest: { nil },
                    unreadableInstallation: nil,
                    resumeError: nil,
                    onDiscardInstallation: { _ in },
                    onOpen: { _ in },
                    onFilesRemain: { _ in },
                    onScanCode: {},
                    onEnterCode: {},
                    onRestoreSaved: { _ in }
                )
            },
            isDrawn: isDrawn
        )
    }

    /// A code form that reads every code as `info`, and restores over `host`,
    /// or starts no restore or join when there is none. iOS refuses bae the
    /// local network when `localNetworkRefused`.
    func codeForm(
        reading info: BridgeCodeInfo? = nil,
        restoringOver host: FakeBridgeHost? = nil,
        localNetworkRefused: Bool = false
    ) -> BootstrapCodeForm {
        BootstrapCodeForm(
            entry: .code,
            decodeCode: { _ in
                guard let info else { throw UnservedRead() }
                return info
            },
            makeBootstrap: {
                guard let host else {
                    preconditionFailure("the scene starts no restore or join")
                }
                return host.bootstrap(
                    deviceName: "iPhone",
                    bugReporter: BugReports(CoreBugReporter())
                )
            },
            unfinishedSetup: { _ in nil },
            unfinishedJoinFor: { _ in nil },
            localNetwork: LocalNetworkAccess(refused: localNetworkRefused),
            bugReporter: BugReports(CoreBugReporter()),
            onLibraryReady: { _, _ in }
        )
    }

    /// Start removing `library`, which runs at `step` until the scene ends.
    func startRemoving(_ library: BridgeLibrary, at step: BridgeClosingProgress) {
        removals = makeRemovals(removingAt: step)
        removals.remove(closedLibrary: library, losing: .counted(holdsUnsent: false))
    }

    private func makeSetup() -> LibrarySetup {
        LibrarySetup(
            listLibraries: { [libraries] in .stub(libraries) },
            libraryStanding: { [standing] _ in standing },
            createLibrary: { _, _ in throw UnservedRead() },
            savedRestoreCodes: { [savedCodes] in .preview(savedCodes) },
            forgetSavedRestoreCode: { _ in throw UnservedRead() },
            unfinishedSetup: { [unreadableInstallation] _ in
                guard let unreadableInstallation else { return nil }
                throw BridgeError.Diagnostic(
                    category: .unfinishedInstallationUnreadable(
                        libraryId: unreadableInstallation
                    ),
                    detail: "invalid store settings: EOF while parsing"
                )
            },
            unfinishedJoinFor: { _ in throw UnservedRead() },
            discardUnfinishedInstallation: { _ in throw UnservedRead() },
            makeBootstrap: { preconditionFailure("a shot starts no restore or join") },
            makeLocalNetwork: { LocalNetworkAccess(refused: false) },
            makeSetupSteps: { preconditionFailure("a shot runs no library setup") },
            bugReporter: BugReports(CoreBugReporter())
        )
    }

    /// The removals of this iPhone: counting a library's unsent changes
    /// answers `unsent`, and a removal runs at `step` and never ends, or
    /// fails at once when there is none.
    private func makeRemovals(removingAt step: BridgeClosingProgress?) -> LibraryRemovals {
        LibraryRemovals(
            makeOpenProgress: {
                LibraryOpenProgress(
                    host: TemporaryHost.shared,
                    bugReporter: BugReports(CoreBugReporter())
                )
            },
            makeRemovalSteps: {
                guard let step else { preconditionFailure("a shot removes only at a step") }
                return LibraryClosingSteps(host: TemporaryHost.shared, at: step)
            },
            makeFinishingSteps: { preconditionFailure("a shot finishes no removal") },
            beforeRemoval: { [unsent] _, _ in
                BridgeBeforeRemoval(holdsUnsent: try unsent.get(), computerAway: nil)
            },
            removeClosed: { _, _, _ in
                try await Task.sleep(for: .seconds(3_600))
                throw UnservedRead()
            },
            removeUnopenable: { _, _ in throw UnservedRead() },
            finishDeletion: { _, _ in throw UnservedRead() },
            findUnfinished: { nil },
            finishUnfinished: { _ in .removed },
            unanswered: removing
        )
    }
}

/// A call a welcome scene serves no answer to.
private struct UnservedRead: Error {}
