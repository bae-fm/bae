import AVFoundation
import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("WelcomeScreen")

/// The welcome: its first screen, and over it the flows it starts, each with
/// its own state: scanning or entering a code, restoring from a saved code,
/// and going on with a join or restore this iPhone has under way, which the
/// first screen does once, as it first shows, a join first.
struct WelcomeScreen: View {
    /// The library to ask about removing as the first screen shows.
    let askingToRemove: String?
    /// A restored or joined library's open store, with the error a partly
    /// finished restore or join reported.
    let onLibraryReady: @MainActor (OpenedLibrary, BridgeError?) -> Void
    let onOpen: (BridgeLibrary) -> Void
    let onFilesRemain: (DisplayError?) -> Void

    private enum Mode {
        case home
        /// Enter code, or the scanner as it appears when `scanning`.
        case code(scanning: Bool)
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
    /// Whether the first screen already asked about `askingToRemove`.
    @State
    private var askedToRemove = false
    @State
    private var cameraRefused: DisplayError?

    var body: some View {
        switch mode {
        case .home:
            home(asking: askedToRemove ? nil : askingToRemove)
                .task { await resumeUnfinished() }
                .onDisappear { askedToRemove = true }
                .failureAlert($cameraRefused)
        case .code(let scanning):
            codeScreen(.code, scanning: scanning)
        case .restoreSaved(let saved):
            codeScreen(.restoreSaved(saved))
        case .resume(let join):
            codeScreen(.resume(join))
        case .resumeRestore(let restore):
            codeScreen(.resumeRestore(restore))
        }
    }

    private func home(asking: String?) -> some View {
        WelcomeHome(
            askingToRemove: asking,
            unreadableInstallation: unreadableInstallation,
            resumeError: resumeError,
            onDiscardInstallation: discardInstallation,
            onOpen: onOpen,
            onFilesRemain: onFilesRemain,
            onScanCode: scan,
            onEnterCode: { mode = .code(scanning: false) },
            onRestoreSaved: { mode = .restoreSaved($0.code) }
        )
    }

    /// The flow `entry` starts, over the first screen.
    private func codeScreen(
        _ entry: BootstrapCodeForm.Entry,
        scanning: Bool = false
    ) -> some View {
        CodeEntryScreen(
            form: setup.bootstrapForm(entry: entry, onLibraryReady: onLibraryReady),
            scanning: scanning,
            onClose: { mode = .home },
            background: { home(asking: nil) }
        )
    }

    /// Open the scanner once bae may use the camera, asking the person
    /// first. An iPhone with no camera, such as the simulator, opens it at
    /// once and shows its black picture. A refused camera says so.
    private func scan() {
        guard AVCaptureDevice.default(for: .video) != nil else {
            mode = .code(scanning: true)
            return
        }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            mode = .code(scanning: true)
        case .notDetermined:
            Task {
                if await AVCaptureDevice.requestAccess(for: .video) {
                    mode = .code(scanning: true)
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
            line: String(localized: "Camera permission is required to scan QR codes")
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
