import AVFoundation
import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("WelcomeScreen")

/// The welcome: its first screen, and over it the flows it starts, each with
/// its own state: scanning or entering a code, restoring from a saved code,
/// and going on with a join or restore this iPhone has under way, which the
/// first screen does once, as it first shows, a join first.
public struct WelcomeScreen: View {
    @CountsBody(WelcomeScreen.self)
    private var countsBody

    /// Takes the library to ask about removing as the first screen shows;
    /// nil when none waits.
    let takeRemovalRequest: () -> String?
    /// A restored or joined library's open store, with the error a partly
    /// finished restore or join reported.
    let onLibraryReady: @MainActor (OpenedLibrary, BridgeError?) -> Void
    let onOpen: (BridgeLibrary) -> Void
    let onFilesRemain: (DisplayError?) -> Void
    /// The camera Scan code reads from, or nil when there is none, as on the
    /// simulator.
    let findCamera: () -> AVCaptureDevice?

    private enum Mode {
        case home
        /// Enter code, or the scanner reading from `scanner` when there is
        /// one.
        case code(scanner: ScannerCamera?)
        /// Restore from a code coven saved in iCloud Keychain.
        case restoreSaved(BridgeSavedRestoreCode)
        /// A join this iPhone had under way when bae stopped, continued on
        /// its waiting screen.
        case resume(BridgeUnfinishedJoin)
        /// A restore onto this iPhone that stopped after it recorded itself,
        /// finished at once.
        case resumeRestore(BridgeUnfinishedRestore)
    }

    @Environment(LibrarySetup.self)
    private var setup

    @State
    private var mode = Mode.home
    @State
    private var resumeError: DisplayError?
    @State
    private var unreadableInstallation: String?
    /// Whether the first screen already went on with what was under way. It
    /// does so once: Back from a join that failed again shows the first
    /// screen, and the next start goes on with it.
    @State
    private var resumed = false
    @State
    private var cameraRefused: DisplayError?

    public init(
        takeRemovalRequest: @escaping () -> String?,
        onLibraryReady: @escaping @MainActor (OpenedLibrary, BridgeError?) -> Void,
        onOpen: @escaping (BridgeLibrary) -> Void,
        onFilesRemain: @escaping (DisplayError?) -> Void,
        findCamera: @escaping () -> AVCaptureDevice?
    ) {
        self.takeRemovalRequest = takeRemovalRequest
        self.onLibraryReady = onLibraryReady
        self.onOpen = onOpen
        self.onFilesRemain = onFilesRemain
        self.findCamera = findCamera
    }

    public var body: some View {
        Group {
            switch mode {
            case .home:
                home(takeRemovalRequest: takeRemovalRequest)
                    .readTaskUntilComplete { await resumeUnfinished() }
                    .failureAlert($cameraRefused)
            case .code(let scanner):
                codeScreen(.code, scanner: scanner)
            case .restoreSaved(let saved):
                codeScreen(.restoreSaved(saved))
            case .resume(let join):
                codeScreen(.resume(join))
            case .resumeRestore(let restore):
                codeScreen(.resumeRestore(restore))
            }
        }
        .countsLayout(countsBody)
    }

    private func home(takeRemovalRequest: @escaping () -> String?) -> some View {
        IosWelcomeLibraries(
            takeRemovalRequest: takeRemovalRequest,
            unreadableInstallation: unreadableInstallation,
            resumeError: resumeError,
            onDiscardInstallation: discardInstallation,
            onOpen: onOpen,
            onFilesRemain: onFilesRemain,
            onScanCode: scan,
            onEnterCode: { mode = .code(scanner: nil) },
            onRestoreSaved: { mode = .restoreSaved($0.code) }
        )
    }

    /// The flow `entry` starts, over the first screen.
    private func codeScreen(
        _ entry: BootstrapCodeForm.Entry,
        scanner: ScannerCamera? = nil
    ) -> some View {
        IosWelcomeAddCode(
            form: setup.bootstrapForm(entry: entry, onLibraryReady: onLibraryReady),
            scanner: scanner,
            onClose: { mode = .home },
            // The welcome under a flow asks about no removal.
            background: { home(takeRemovalRequest: { nil }) }
        )
    }

    /// Open the scanner once bae may use the camera, asking the person
    /// first. With no camera, as on the simulator, it opens at once and
    /// shows its black picture. A refused camera says so.
    private func scan() {
        guard let camera = findCamera() else {
            mode = .code(scanner: ScannerCamera.none)
            return
        }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            mode = .code(scanner: .device(camera))
        case .notDetermined:
            Task {
                if await AVCaptureDevice.requestAccess(for: .video) {
                    mode = .code(scanner: .device(camera))
                }
                else {
                    refuseCamera()
                }
            }
        case .denied, .restricted:
            refuseCamera()
        @unknown default:
            refuseCamera()
        }
    }

    private func refuseCamera() {
        logger.info("camera access refused; the code can still be typed")
        cameraRefused = DisplayError(
            line: String(localized: "Camera permission is required to scan QR codes.")
        )
    }

    /// Go on with what this iPhone has under way, one at a time: a join's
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
                "Listing what is under way failed: \(String(reflecting: error))"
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
    /// this iPhone, then list what is under way again: another may be
    /// unreadable too, and a join that can resume goes on.
    private func discardInstallation(_ libraryId: String) async {
        do {
            try await setup.discardUnfinishedInstallation(libraryId)
        }
        catch is CancellationError {
            return
        }
        catch {
            logger.error(
                "Discarding the unfinished installation failed: \(String(reflecting: error))"
            )
            resumeError = DisplayError(error)
            return
        }
        resumed = false
        await resumeUnfinished()
    }
}
