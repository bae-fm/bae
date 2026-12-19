import BaeKit
import BaeKitServices
import Foundation
import SettingsWindow
import Sparkle

/// bae's directory under the launch environment's `HOME`, which a UI test
/// sets to get a fresh one. A UI test's launch that creates its own library
/// keeps its directory in a folder named for its process: its keys are in the
/// process's memory, so a library an earlier process of the same `HOME` made
/// could not be opened. That folder gets the catalog server `HOME`'s bae
/// folder names, if it names one. Building it creates it; without it no library
/// can be found or created, so a failure stops the launch with the reason.
private func baeAppDir(environment: [String: String]) -> BridgeAppDir {
    guard var home = environment["HOME"], !home.isEmpty else {
        preconditionFailure("HOME is unset, so bae's directory has no location")
    }
    #if DEBUG
        let runHome = home
        let createsLibrary =
            AppRuntime.createsLibraryForUITesting(environment: environment)
        if createsLibrary {
            home += "/process-\(getpid())"
        }
    #endif
    do {
        let appDir = try BridgeAppDir(home: home)
        #if DEBUG
            if createsLibrary {
                copyTestCatalogServer(from: runHome, to: home)
            }
        #endif
        return appDir
    }
    catch {
        preconditionFailure(
            "bae's directory under \(home) could not be created: \(error)"
        )
    }
}

#if DEBUG
    /// Copies the file naming a UI test's catalog server from the bae folder
    /// under `runHome` to the one under `home`, when the run wrote one. Core
    /// reads it as the library opens.
    private func copyTestCatalogServer(from runHome: String, to home: String) {
        let file = ".bae/host-test-catalog-server"
        guard FileManager.default.fileExists(atPath: "\(runHome)/\(file)")
        else { return }
        do {
            try FileManager.default.copyItem(
                atPath: "\(runHome)/\(file)",
                toPath: "\(home)/\(file)"
            )
        }
        catch {
            preconditionFailure(
                "the test's catalog server could not be copied to \(home): \(error)"
            )
        }
    }
#endif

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
    let wiring: HostWiring
    let openLocalHandle:
        @Sendable (String, Bool, BridgeLibraryOpening) throws
            -> AppHandle
    let mediaControlService: MediaControlService
    /// The name this Mac registers under when it joins or sets up a library.
    let deviceName: String
    let librarySetup: LibrarySetup
    let libraryRemovals: LibraryRemovals
    let updaterController: SPUStandardUpdaterController
    let checkForUpdatesViewModel: CheckForUpdatesViewModel

    convenience init(bugReports: BugReports) {
        let diagnostics = BaeDiagnostics.configure(
            source: "macos",
            edition: baeAppEdition,
            bugReporter: bugReports
        )
        let host = makeHost(
            diagnostics: diagnostics,
            appDir: baeAppDir(environment: baeAppProcessEnvironment)
        )
        let wiring = HostWiring.live(host: host, bugReporter: bugReports)
        #if DEBUG
            let fixture = UITestFixture(
                path: AppRuntime.libraryFixtureForUITesting(
                    environment: baeAppProcessEnvironment
                )
            )
            let openLocalHandle:
                @Sendable (
                    String, Bool, BridgeLibraryOpening
                ) throws -> AppHandle = { libraryId, restorePlayback, opening in
                    if let fixturePath = fixture.take() {
                        return try initAppOnFixture(
                            libraryId: libraryId,
                            restorePlayback: restorePlayback,
                            fixturePath: fixturePath,
                            host: host,
                            opening: opening
                        )
                    }
                    return try wiring.openHandle(
                        libraryId,
                        restorePlayback,
                        opening
                    )
                }
        #else
            let openLocalHandle = wiring.openHandle
        #endif
        let deviceName = currentDeviceName()
        self.init(
            host: host,
            wiring: wiring,
            diagnostics: diagnostics,
            deviceName: deviceName,
            librarySetup: LibrarySetup.live(
                host: host,
                deviceName: deviceName,
                bugReporter: bugReports,
                wiring: wiring
            ),
            bugReports: bugReports,
            openLocalHandle: openLocalHandle
        )
    }

    /// The services over `host`, with the welcome's library setup that
    /// reads codes and runs restores and joins over it.
    init(
        host: BridgeHost,
        wiring: HostWiring,
        diagnostics: BridgeDiagnostics,
        deviceName: String,
        librarySetup: LibrarySetup,
        bugReports: BugReports,
        openLocalHandle:
            @escaping @Sendable (String, Bool, BridgeLibraryOpening) throws
            -> AppHandle
    ) {
        self.host = host
        self.wiring = wiring
        self.openLocalHandle = openLocalHandle
        self.diagnostics = diagnostics
        self.deviceName = deviceName
        mediaControlService = MediaControlService()
        self.librarySetup = librarySetup
        libraryRemovals = LibraryRemovals.live(
            host: host,
            wiring: wiring
        )
        // `startSelfUpdates` starts it once the app has launched, in the build
        // that updates itself.
        updaterController = SPUStandardUpdaterController(
            startingUpdater: false,
            updaterDelegate: nil,
            userDriverDelegate: nil
        )
        checkForUpdatesViewModel = CheckForUpdatesViewModel(
            updater: updaterController.updater
        )
    }
}
