import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SettingsWindow
import SwiftUI
import os.log

private let logger = Logger.bae("WelcomeView")

/// First-run and add-a-library entry point. A thin switcher over the flows:
/// choose, the code sheets over it, and restore from a saved code, each with
/// its own state. A flow's `@State` starts fresh every time it appears, since
/// every flow is entered from the chooser, so nothing leaks between flows.
public struct WelcomeView: View {
    @CountsBody(WelcomeView.self)
    private var countsBody

    /// A created, restored or joined library's open store, with the error a
    /// partly finished restore or join reported.
    let onLibraryReady: @MainActor (OpenedLibrary, BridgeError?) -> Void
    /// Open one of this Mac's libraries by id.
    let onOpenLibrary: (String) -> Void
    /// Finish the reset or restore of a library's copy on this Mac that
    /// stopped partway, with the one call that finishes it.
    let onFinishReplacement: (String, BridgeReplacedBy) -> Void
    let onResetFromCloud: (String) -> Void
    /// Run again the step that `loadError` says failed, which its notice
    /// offers when `LoadError.offersRetry` says so.
    let onRetry: (LoadError) -> Void
    /// A failed library open or dev reset, shown as the chooser's inline
    /// callout, shown again when Back returns to the chooser from a flow a
    /// menu item opened directly.
    let loadError: LoadError?
    /// What launch found wrong, shown above `loadError` and never replaced by
    /// it.
    let launchProblems: LaunchProblems
    let canDeleteActiveLibrary: Bool
    private let scannerCamera: ScannerCamera

    public enum Mode {
        case choose
        /// The step that asks the creator's name, then creates a library.
        case create
        /// Restore from a code coven saved in iCloud Keychain.
        case restoreSaved(BridgeSavedRestoreCode)
        /// The Enter code sheet for a code the person types or pastes, or the
        /// scanner for one they scan, open as it appears when `scanning`.
        case code(scanning: Bool)
        /// A join this device had under way when bae stopped, continued on
        /// its waiting screen.
        case resume(BridgeUnfinishedJoin)
        /// A restore onto this device that stopped after it recorded itself,
        /// finished at once; if that fails, the Enter code sheet says why.
        case resumeRestore(BridgeUnfinishedRestore)
    }

    @Environment(LibrarySetup.self)
    private var setup

    @State
    private var mode: Mode
    /// Listing the joins or restores under way failed; shown above the
    /// chooser.
    @State
    private var resumeError: DisplayError?
    /// The library whose unfinished join or restore on this Mac can't be
    /// read, which the listing failed on: the chooser offers to discard it.
    @State
    private var unreadableInstallation: String?
    /// Whether the chooser already went on with what was under way. It does
    /// so once, as it first shows: Back from a join or restore that failed
    /// again shows the chooser, and the next start goes on with it.
    @State
    private var resumed = false
    /// Libraries on this Mac and the restore codes saved for others, which
    /// the first screen shows. They outlast each code screen that takes the
    /// first screen's place.
    @State
    private var listings = WelcomeListings()

    public init(
        scannerCamera: @escaping ScannerCamera,
        onLibraryReady:
            @escaping @MainActor (OpenedLibrary, BridgeError?) -> Void,
        onOpenLibrary: @escaping (String) -> Void,
        onFinishReplacement: @escaping (String, BridgeReplacedBy) -> Void,
        onResetFromCloud: @escaping (String) -> Void,
        onRetry: @escaping (LoadError) -> Void,
        loadError: LoadError? = nil,
        launchProblems: LaunchProblems = .none,
        initialMode: Mode = .choose,
        canDeleteActiveLibrary: Bool
    ) {
        self.scannerCamera = scannerCamera
        self.onLibraryReady = onLibraryReady
        self.onOpenLibrary = onOpenLibrary
        self.onFinishReplacement = onFinishReplacement
        self.onResetFromCloud = onResetFromCloud
        self.onRetry = onRetry
        self.loadError = loadError
        self.launchProblems = launchProblems
        self.canDeleteActiveLibrary = canDeleteActiveLibrary
        _mode = State(initialValue: initialMode)
    }

    public var body: some View {
        Group {
            switch mode {
            case .choose:
                chooser
                    .readTask { await resumeUnfinished() }
            case .create:
                MacWelcomeCreate(
                    form: setup.createForm { onLibraryReady($0, nil) },
                    onCancel: { mode = .choose }
                )
            case .restoreSaved(let saved):
                BootstrapCodeView(
                    form: codeForm(.restoreSaved(saved)),
                    scannerCamera: scannerCamera,
                    onBack: { mode = .choose }
                )
            case .code(let scanning):
                codeScreen(.code, scanning: scanning)
            case .resume(let join):
                codeScreen(.resume(join))
            case .resumeRestore(let restore):
                codeScreen(.resumeRestore(restore))
            }
        }
        .countsLayout(countsBody)
    }

    private var chooser: some View {
        VStack(spacing: 0) {
            if let resumeError {
                MacNotice(error: resumeError)
                    .padding()
            }
            MacWelcomeHome(
                loadError: loadError,
                launchProblems: launchProblems,
                canDeleteActiveLibrary: canDeleteActiveLibrary,
                onOpenLibrary: onOpenLibrary,
                onFinishReplacement: onFinishReplacement,
                onResetFromCloud: onResetFromCloud,
                onRetry: onRetry,
                unreadableInstallation: unreadableInstallation,
                onDiscardInstallation: discardInstallation,
                onCreate: { mode = .create },
                restoreCodes: { codes, disabled in
                    KeychainRestoreContainer(
                        codes: codes,
                        disabled: disabled,
                        onRestore: { mode = .restoreSaved($0.code) }
                    )
                    .padding(.top, ThemeSpace.group + ThemeSpace.line)
                },
                onScanCode: { mode = .code(scanning: true) },
                onEnterCode: { mode = .code(scanning: false) },
                listings: listings
            )
        }
    }

    /// The code sheets over the chooser, for the flow `entry` opens.
    private func codeScreen(
        _ entry: BootstrapCodeForm.Entry,
        scanning: Bool = false
    ) -> some View {
        MacWelcomeAddCode(
            form: codeForm(entry),
            scanning: scanning,
            scannerCamera: scannerCamera,
            onClose: { mode = .choose },
            background: { chooser }
        )
    }

    /// Go on with what this device has under way, one at a time: a join's
    /// waiting screen, so bae goes on checking for its approval, or else a
    /// restore that stopped after it recorded itself, finished at once.
    private func resumeUnfinished() async {
        guard !resumed else { return }
        resumed = true
        resumeError = nil
        unreadableInstallation = nil
        do {
            if let join = try await setup.unfinishedJoins().first {
                mode = .resume(join)
            }
            else if let restore = try await setup.unfinishedRestores().first {
                mode = .resumeRestore(restore)
            }
        }
        catch is CancellationError {}
        catch {
            logger.error(
                "listing what is under way failed: \(String(reflecting: error))"
            )
            if let libraryId = (error as? BridgeError)?
                .unreadableInstallationLibraryId
            {
                unreadableInstallation = libraryId
            }
            else {
                resumeError = DisplayError(error)
            }
        }
    }

    /// Delete the unreadable unfinished join or restore of `libraryId` from
    /// this Mac, then list what is under way again: another may be unreadable
    /// too, and a join that can resume goes on.
    private func discardInstallation(_ libraryId: String) async {
        do {
            try await setup.discardUnfinishedInstallation(libraryId)
        }
        catch is CancellationError {
            return
        }
        catch {
            logger.error(
                "discarding the unfinished installation failed: \(String(reflecting: error))"
            )
            resumeError = DisplayError(error)
            return
        }
        resumed = false
        await resumeUnfinished()
    }

    /// The code screen keeps the first form it is handed for as long as it
    /// shows; switching flows gives it a fresh one.
    private func codeForm(
        _ entry: BootstrapCodeForm.Entry
    ) -> BootstrapCodeForm {
        setup.bootstrapForm(entry: entry, onLibraryReady: onLibraryReady)
    }
}
