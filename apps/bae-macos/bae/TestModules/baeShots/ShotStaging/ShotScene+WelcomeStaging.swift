import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import WelcomeScreen
@testable import bae

struct UnservedReadError: Error {}

/// Lookups a scene's view makes on appear, counted as they are answered: the
/// view is ready once they are in.
@MainActor
@Observable
final class CountedReads {
    private(set) var answered = 0
    /// The libraries on this Mac the listing answers.
    let libraries: [BridgeLibrary]
    /// The restore codes the saved-code listing answers.
    let savedCodes: [BridgeSavedRestoreEntry]
    /// The library whose unfinished join the listing of joins fails on, as
    /// unreadable.
    let unreadableInstallation: String?

    init(
        libraries: [BridgeLibrary] = [],
        savedCodes: [BridgeSavedRestoreEntry] = [],
        unreadableInstallation: String? = nil
    ) {
        self.libraries = libraries
        self.savedCodes = savedCodes
        self.unreadableInstallation = unreadableInstallation
    }

    /// How many reads the welcome window makes as it appears: the two lists,
    /// and the listing of joins when it fails.
    var reads: Int { unreadableInstallation == nil ? 2 : 3 }

    var setup: LibrarySetup {
        let base = LibrarySetup.stub()
        return LibrarySetup(
            listLibraries: { [self] in
                await answer()
                return .stub(libraries)
            },
            libraryStanding: { _ in throw UnservedReadError() },
            createLibrary: { _, _ in throw UnservedReadError() },
            savedRestoreCodes: { [self] in
                await answer()
                return .preview(savedCodes)
            },
            forgetSavedRestoreCode: { _ in throw UnservedReadError() },
            unfinishedJoins: { [self] in
                guard let unreadableInstallation else { return [] }
                await answer()
                throw BridgeError.Diagnostic(
                    category: .unfinishedInstallationUnreadable(
                        libraryId: unreadableInstallation
                    ),
                    detail: "invalid store settings: EOF while parsing"
                )
            },
            unfinishedJoinFor: { _ in throw UnservedReadError() },
            unfinishedRestores: { [] },
            discardUnfinishedInstallation: { _ in throw UnservedReadError() },
            makeBootstrap: {
                LibraryBootstrap(
                    host: BaeHost.inTemporaryFolder(),
                    deviceName: "Preview Device",
                    bugReporter: BugReports(CoreBugReporter())
                )
            },
            makeSetupSteps: { base.setupSteps() },
            bugReporter: BugReports(CoreBugReporter())
        )
    }

    /// A read of a closed library's status that answers `status`.
    func readStanding(_ status: BridgeLibraryStanding)
        -> @Sendable (String) async -> BridgeLibraryStanding
    {
        { [self] _ in
            await answer()
            return status
        }
    }

    private func answer() {
        answered += 1
    }
}

extension ShotScene {
    /// The first screen over `libraries`, with `removals` as the work
    /// under way.
    static func welcomeStage(
        libraries: [BridgeLibrary],
        savedCodes: [BridgeSavedRestoreEntry] = [],
        loadError: LoadError? = nil,
        unreadableInstallation: String? = nil,
        removals: LibraryRemovals = PreviewData.welcomeRemovals()
    ) -> ShotStage {
        let reads = CountedReads(
            libraries: libraries,
            savedCodes: savedCodes,
            unreadableInstallation: unreadableInstallation
        )
        return ShotStage(
            ShotScenes.welcome(
                initialMode: .choose,
                setup: reads.setup,
                removals: removals,
                loadError: loadError
            )
        ) { reads.answered == reads.reads }
    }

    /// The welcome window's content over `libraries`, with a placeholder
    /// where the restore codes `savedCodes` list would draw, as the
    /// component's preview draws a slot.
    static func welcomeChildrenStage(
        libraries: [BridgeLibrary],
        savedCodes: [BridgeSavedRestoreEntry]
    ) -> ShotStage {
        let reads = CountedReads(
            libraries: libraries,
            savedCodes: savedCodes,
            unreadableInstallation: nil
        )
        return ShotStage(
            ShotScenes.welcomeHome(
                setup: reads.setup,
                restoreCodes: { _, _, _ in
                    AnyView(
                        PreviewSlot("Content")
                            .frame(maxWidth: WelcomeLayout.columnWidth)
                    )
                }
            )
        ) { reads.answered == reads.reads }
    }

    /// The Enter code sheet's state: the code is read as `info` when the
    /// person chooses Continue, and nothing it starts reaches a library.
    static func enterCodeForm(
        reading info: BridgeCodeInfo? = nil
    ) -> BootstrapCodeForm {
        BootstrapCodeForm(
            entry: .code,
            decodeCode: { _ in
                guard let info else { throw UnservedReadError() }
                return info
            },
            makeBootstrap: {
                LibraryBootstrap(
                    host: BaeHost.inTemporaryFolder(),
                    deviceName: "Preview Device",
                    bugReporter: BugReports(CoreBugReporter())
                )
            },
            unfinishedJoins: { [] },
            unfinishedRestores: { [] },
            unfinishedJoinFor: { _ in nil },
            bugReporter: BugReports(CoreBugReporter()),
            onLibraryReady: { _, _ in }
        )
    }
}

extension PreviewData {
    /// The libraries the welcome boards show: Home music, stored in the
    /// person's Dropbox, and Odile's records, which never synced.
    static let boardLibraries: [BridgeLibrary] = [homeMusic, odilesRecords]

    /// The library whose unfinished join the welcome boards show as one this
    /// Mac can't read.
    static let unreadableInstallationId = "3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81"

    /// A library with no cloud home, which offers Delete in place of
    /// Remove.
    static let odilesRecords = BridgeLibrary(
        id: "lib-odiles-records",
        name: "Odile’s records",
        path: "/Users/preview/Music/bae/Odile’s records",
        state: .openable(storage: nil),
        isActive: false,
        offersOpen: true
    )
}
