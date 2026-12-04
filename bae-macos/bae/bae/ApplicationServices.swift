import BaeKit
import Foundation
import Sparkle

/// bae's directory under the launch environment's `HOME`, which a UI test
/// sets to get a fresh one. A UI test's launch that creates its own library
/// keeps its directory in a folder named for its process: its keys are in the
/// process's memory, so a library an earlier process of the same `HOME` made
/// could not be opened. Building it creates it; without it no library can be
/// found or created, so a failure stops the launch with the reason.
private func baeAppDir(environment: [String: String]) -> BridgeAppDir {
    guard var home = environment["HOME"], !home.isEmpty else {
        preconditionFailure("HOME is unset, so bae's directory has no location")
    }
    #if DEBUG
        if AppRuntime.createsLibraryForUITesting(environment: environment) {
            home += "/process-\(getpid())"
        }
    #endif
    do {
        return try BridgeAppDir(home: home)
    }
    catch {
        preconditionFailure(
            "bae's directory under \(home) could not be created: \(error)"
        )
    }
}

/// The process's host. A UI test's launch keeps its keys and credentials in
/// an in-memory keychain, so the tests never read or write the login keychain.
@MainActor
private func makeHost(
    diagnostics: BridgeDiagnostics,
    appDir: BridgeAppDir
) -> BridgeHost {
    #if BAE_TEST_KEYRING
        if AppRuntime.usesTestKeyring(environment: baeAppProcessEnvironment) {
            return BaeHost.make {
                try BridgeHost.withTestKeyring(
                    diagnostics: diagnostics,
                    appDir: appDir
                )
            }
        }
    #endif
    return BaeHost.make(diagnostics: diagnostics, appDir: appDir)
}

/// This Mac's name as the person sees it, which other devices show for it.
private func currentDeviceName() -> String {
    guard let name = Host.current().localizedName else {
        preconditionFailure("this Mac has no computer name")
    }
    return name
}

/// The installed application's process-wide services, built together so an
/// inert preview or test host starts none of them.
@MainActor
final class ApplicationServices {
    let diagnostics: BridgeDiagnostics
    let host: BridgeHost
    let mediaControlService: MediaControlService
    /// The name this Mac registers under when it joins or sets up a library.
    let deviceName: String
    let librarySetup: LibrarySetup
    let libraryRemovals: LibraryRemovals
    let updaterController: SPUStandardUpdaterController
    let checkForUpdatesViewModel: CheckForUpdatesViewModel

    init(bugReports: BugReports) {
        diagnostics = BaeDiagnostics.configure(
            source: "macos",
            edition: baeAppEdition,
            bugReporter: bugReports
        )
        host = makeHost(
            diagnostics: diagnostics,
            appDir: baeAppDir(environment: baeAppProcessEnvironment)
        )
        mediaControlService = MediaControlService()
        deviceName = currentDeviceName()
        librarySetup = LibrarySetup.live(
            host: host,
            deviceName: deviceName,
            bugReporter: bugReports
        )
        libraryRemovals = LibraryRemovals.live(
            host: host,
            bugReporter: bugReports
        )
        #if DEBUG
            let updaterController = SPUStandardUpdaterController(
                startingUpdater: false,
                updaterDelegate: nil,
                userDriverDelegate: nil
            )
        #else
            let updaterController = SPUStandardUpdaterController(
                startingUpdater: true,
                updaterDelegate: nil,
                userDriverDelegate: nil
            )
        #endif
        self.updaterController = updaterController
        checkForUpdatesViewModel = CheckForUpdatesViewModel(
            updater: updaterController.updater
        )
    }
}
