import BaeKit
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
    /// What the app shows, from the launch through each library it opens.
    @State
    private var holder: AppSessionHolder
    /// Where views record their bodies' runs, for a UI test's launch.
    private let swiftUIWork: SwiftUIWorkLog?

    init() {
        // Telemetry first, from compiled-in values only, so the sink exists for
        // every later launch step. The host and the keychain hold it from here.
        let bugReports = BugReports(CoreBugReporter())
        let diagnostics = BaeDiagnostics.configure(
            source: "ios",
            edition: appEdition,
            bugReporter: bugReports
        )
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
        let environment = ProcessInfo.processInfo.environment
        #if DEBUG
        swiftUIWork =
            AppRuntime.isUITesting(environment: environment) ? SwiftUIWorkLog() : nil
        #else
        swiftUIWork = nil
        #endif
        _holder = State(
            initialValue: AppSessionHolder(
                launch: Self.launch(
                    diagnostics: diagnostics,
                    environment: environment
                ),
                environment: environment,
                diagnostics: diagnostics,
                bugReports: bugReports
            )
        )
    }

    var body: some Scene {
        WindowGroup {
            ContentView(holder: holder)
                .appAppearance()
                .environment(\.swiftUIWork, swiftUIWork)
        }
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
                if case BridgeError.Diagnostic(category: .keyring, detail: _) =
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
            logger.error(
                "OAuth registration failed: \(String(reflecting: error))"
            )
            signInSettings = DisplayError(error)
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
            return try BaeHost.startWithTestKeyring(
                diagnostics: diagnostics,
                appDir: try BridgeAppDir.temporary()
            )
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
