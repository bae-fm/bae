import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import IosWelcome
@testable import ShotsHarness

/// This iPhone as a welcome scene stages it: the libraries it lists, the
/// restore codes saved in iCloud Keychain, an unfinished join it can't read,
/// what counting a library's unsent changes answers, and how a library
/// stands when its details read it. It serves the reads
/// the welcome makes as it shows, counted as they are answered, and starts
/// no restore, join or removal of its own. A scene builds its screen with
/// `stage`, which is ready once the reads it names have been answered.
@MainActor
final class ShotWelcome {
    /// The reads answered so far.
    private let answered = AnsweredReads()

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

    /// The reads the welcome's first screen makes as it shows: its two lists,
    /// the joins under way and, when that listing doesn't fail, the restores.
    var firstScreenReads: Int { unreadableInstallation == nil ? 4 : 3 }

    /// The reads the first screen makes under a code's flow, which lists
    /// libraries and codes alone.
    static let homeReads = 2

    /// `screen` drawn as the app's window draws it, over the screen's
    /// colour, with what the welcome reads; ready once `reads` reads have
    /// been answered and `isReady` holds, and drawn once `isDrawn` holds.
    func stage(
        _ screen: some View,
        reads: Int,
        isReady: @escaping @MainActor () -> Bool = { true },
        isDrawn: @escaping @MainActor (UIView) -> Bool = { _ in true }
    ) -> ShotStage {
        ShotStage(
            screen
                .background(Theme.background)
                .environment(setup)
                .environment(removals)
                .environment(bugReports)
                .environment(WelcomeListings()),
            isReady: { [answered] in answered.count >= reads && isReady() },
            isDrawn: isDrawn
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
            reads: firstScreenReads + (removalRequest == nil ? 0 : 1)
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
            reads: scanner == nil ? Self.homeReads : 0,
            isDrawn: isDrawn
        )
    }

    /// A code form that reads every code as `info`, and starts no restore
    /// or join.
    func codeForm(reading info: BridgeCodeInfo? = nil) -> BootstrapCodeForm {
        BootstrapCodeForm(
            entry: .code,
            decodeCode: { _ in
                guard let info else { throw UnservedRead() }
                return info
            },
            makeBootstrap: { preconditionFailure("a shot starts no restore or join") },
            unfinishedJoins: { [] },
            unfinishedRestores: { [] },
            unfinishedJoinFor: { _ in nil },
            bugReporter: BugReports(CoreBugReporter()),
            onLibraryReady: { _, _ in }
        )
    }

    /// Start removing `library`, which runs at `step` until the scene ends.
    func startRemoving(_ library: BridgeLibrary, at step: BridgeClosingProgress) {
        removals = makeRemovals(removingAt: step)
        removals.remove(closedLibrary: library, losing: .counted(holdsUnsent: false))
    }

    private func answer() {
        answered.count += 1
    }

    private func makeSetup() -> LibrarySetup {
        LibrarySetup(
            listLibraries: { [self] in
                await answer()
                return .stub(libraries)
            },
            libraryStanding: { [standing] _ in standing },
            createLibrary: { _, _ in throw UnservedRead() },
            savedRestoreCodes: { [self] in
                await answer()
                return .preview(savedCodes)
            },
            forgetSavedRestoreCode: { _ in throw UnservedRead() },
            unfinishedJoins: { [self] in
                await answer()
                guard let unreadableInstallation else { return [] }
                throw BridgeError.Diagnostic(
                    category: .unfinishedInstallationUnreadable(
                        libraryId: unreadableInstallation
                    ),
                    detail: "invalid store settings: EOF while parsing"
                )
            },
            unfinishedJoinFor: { _ in throw UnservedRead() },
            unfinishedRestores: { [self] in
                await answer()
                return []
            },
            discardUnfinishedInstallation: { _ in throw UnservedRead() },
            makeBootstrap: { preconditionFailure("a shot starts no restore or join") },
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
            unsentOfClosed: { [self] _, _ in
                await answer()
                return try unsent.get()
            },
            removeClosed: { _, _, _ in
                try await Task.sleep(for: .seconds(3_600))
                throw UnservedRead()
            },
            removeUnopenable: { _, _ in throw UnservedRead() },
            finishDeletion: { _, _ in throw UnservedRead() },
            findUnfinished: { nil },
            finishUnfinished: { _ in }
        )
    }
}

/// How many of a scene's reads have been answered, which the harness
/// observes to know when the scene is ready.
@MainActor
@Observable
private final class AnsweredReads {
    var count = 0
}

/// A call a welcome scene serves no answer to.
private struct UnservedRead: Error {}
