import BaeKit
import BaeKitServices
import IosApp
import IosServices
import SwiftUI
import os.log

private let appEdition: AppEdition = {
    #if BAE_OAUTH_PROVIDERS
    .bae
    #else
    .baeium
    #endif
}()

private let logger = Logger.bae("BaeApp")

@main
struct BaeApp: App {
    /// The app's delegate, which makes what the app shows as it launches.
    @UIApplicationDelegateAdaptor
    private var delegate: AppDelegate

    var body: some Scene {
        WindowGroup {
            switch delegate.launch {
            case .session(let holder):
                ContentView(holder: holder)
                    .appAppearance()
            #if DEBUG
            case .hostedFakeInteractions:
                Color.clear
            #endif
            }
        }
    }

    /// Starts the app's session or gives hosted interactions a window scene.
    static func makeLaunch() -> AppDelegate.Launch {
        let environment = ProcessInfo.processInfo.environment
        // A UI test that cannot end the app reads this line, or its absence,
        // in the app's log: the system's end reached the main thread or not.
        NotificationCenter.default.addObserver(
            forName: UIApplication.willTerminateNotification,
            object: nil,
            queue: nil
        ) { _ in
            logger.info("application will terminate")
            BaeLogger.flushLaunchLog()
        }
        #if DEBUG
        if AppRuntime.hostsFakeInteractions(environment: environment) {
            let pid = ProcessInfo.processInfo.processIdentifier
            logger.info("application launched, pid \(pid), hosting fake interactions")
            return .hostedFakeInteractions
        }
        #endif
        // The host and keychain use this diagnostic sink from startup on.
        let coreReporter = CoreBugReporter()
        let bugReports = BugReports(coreReporter)
        let diagnostics = BaeDiagnostics.configure(
            source: "ios",
            edition: appEdition,
            bugReporter: coreReporter
        )
        return .session(
            AppSessionHolder(
                launch: launch(
                    diagnostics: diagnostics,
                    environment: environment
                ),
                environment: environment,
                diagnostics: diagnostics,
                bugReports: bugReports,
                notifications: .default,
                backgroundTasks: .application
            )
        )
    }

    /// Bring up crash reporting, bae's directory and the host, stopping at
    /// the first that fails, then read the sign-in settings, whose failure
    /// stays visible through the run without stopping it.
    private static func launch(
        diagnostics: BridgeDiagnostics,
        environment: [String: String]
    ) -> AppLaunch {
        BaeCrashReporting.configure(edition: appEdition)
        logger.info(
            "application launched, pid \(ProcessInfo.processInfo.processIdentifier)"
        )
        let host: BridgeHost
        do {
            host = try makeHost(
                diagnostics: diagnostics,
                environment: environment
            )
        }
        catch {
            logger.error("Launch stopped at startup: \(String(reflecting: error))")
            // A keychain that won't open stops the launch as its own step, so
            // it never reads as bae failing to set itself up.
            let step: FailedStep =
                if case BridgeError.Diagnostic(category: .keyring, detail: _, fields: _) =
                    error
                {
                    .secureStorage
                }
                else {
                    .startup
                }
            return .failed(ScreenFailure(step: step, error: DisplayError(error)))
        }
        var signInSettings: DisplayError?
        #if BAE_OAUTH_PROVIDERS
        // The build's provider applications and the sign-in coven presents,
        // before anything can restore, join or sign in.
        do {
            try OAuthSignIn.load()?.register(host: host)
        }
        catch {
            signInSettings = logger.failure("OAuth registration failed", error)
        }
        #endif
        return .ready(host, LaunchProblems(signInSettings: signInSettings))
    }

    /// The process's host. A UI test's launch keeps bae's directory in a
    /// fresh temporary folder and its keys in an in-memory keychain, so a
    /// test never reads the simulator's libraries or keychain.
    private static func makeHost(
        diagnostics: BridgeDiagnostics,
        environment: [String: String]
    ) throws -> BridgeHost {
        #if DEBUG
        if AppRuntime.isUITesting(environment: environment) {
            let host = try BaeHost.startWithTestKeyring(
                diagnostics: diagnostics,
                appDir: try BridgeAppDir.temporary()
            )
            if AppRuntime.createsLibraryForUITesting(environment: environment) {
                host.setTestLaunch(
                    launch: BridgeTestLaunch(
                        firstLibrary: BridgeTestLibrary(
                            name: nil,
                            creatorName: "UI Test",
                            deviceName: "UI Test iPhone"
                        ),
                        fixturePath: AppRuntime.libraryFixtureForUITesting(
                            environment: environment
                        )
                    )
                )
            }
            return host
        }
        #endif
        // bae's directory lives under the Application Support container:
        // iOS app processes have no home directory of their own to put it
        // under. Building it creates it.
        let appDir = try BridgeAppDir(home: dataDirectory().path)
        return try BaeHost.start(diagnostics: diagnostics, appDir: appDir)
    }

    /// The app's Application Support directory, which bae's directory is
    /// under.
    private static func dataDirectory() -> URL {
        FileManager.default
            .urls(
                for: .applicationSupportDirectory,
                in: .userDomainMask
            )[0]
    }
}
