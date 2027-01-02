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
    let onFilesRemain: (BridgeUnfinishedRemoval) -> Void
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
    /// What this iPhone has under way, which the first screen goes on with.
    @State
    private var unfinished = UnfinishedSetups()
    @State
    private var cameraRefused: DisplayError?

    public init(
        takeRemovalRequest: @escaping () -> String?,
        onLibraryReady: @escaping @MainActor (OpenedLibrary, BridgeError?) -> Void,
        onOpen: @escaping (BridgeLibrary) -> Void,
        onFilesRemain: @escaping (BridgeUnfinishedRemoval) -> Void,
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
                    .readTaskUntilComplete {
                        await unfinished.resume(from: setup, goOn: goOn)
                    }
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
            unreadableInstallation: unfinished.unreadableLibraryId,
            resumeError: unfinished.error,
            onDiscardInstallation: {
                await unfinished.discard($0, from: setup, goOn: goOn)
            },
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

    /// Go on with `setup`, which this iPhone has under way.
    private func goOn(with setup: BridgeUnfinishedSetup) {
        switch setup {
        case .join(let join): mode = .resume(join)
        case .restore(let restore): mode = .resumeRestore(restore)
        }
    }
}
