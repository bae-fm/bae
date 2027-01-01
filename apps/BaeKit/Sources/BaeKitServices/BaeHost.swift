import BaeKit
import Foundation

/// Builds the process-lifetime `BridgeHost` the app holds for its whole run:
/// the object that carries bae's directory, the OAuth applications, and the
/// runtime that create, restore, join and sign-in run on.
public enum BaeHost {
    /// Build the host around the telemetry sink and bae's directory, and on
    /// iOS the audio session every library's playback asks before it starts.
    /// Call once at startup, right after `BaeDiagnostics.configure`. Building
    /// it opens the keychain every library's keys are kept in. It throws when
    /// the keychain can't be opened, as a keyring error, or when the OS
    /// refuses the onboarding runtime's worker threads; either leaves the app
    /// unable to restore, join, sign in, or open a library, so the caller
    /// stops the launch and shows why.
    public static func start(
        diagnostics: BridgeDiagnostics,
        appDir: BridgeAppDir
    ) throws -> BridgeHost {
        #if os(iOS)
            try BridgeHost(
                diagnostics: diagnostics,
                appDir: appDir,
                audioFocus: PlaybackAudioSession(),
                // iOS lets Bonjour search with no lock.
                multicast: nil
            )
        #else
            try BridgeHost(diagnostics: diagnostics, appDir: appDir)
        #endif
    }

    /// `start`, stopping the process with the reason when it fails, for a
    /// launch that has no screen for the failure.
    public static func make(
        diagnostics: BridgeDiagnostics,
        appDir: BridgeAppDir
    ) -> BridgeHost {
        make { try start(diagnostics: diagnostics, appDir: appDir) }
    }

    /// Build the host with `construct`, such as a debug app's host whose
    /// keychain stays in memory for its UI tests, stopping the process with
    /// the reason when it fails.
    public static func make(
        _ construct: () throws -> BridgeHost
    ) -> BridgeHost {
        do {
            return try construct()
        }
        catch {
            BaeCrashReporting.describeCrash(over: error)
            preconditionFailure("The host could not start: \(error)")
        }
    }

    #if DEBUG && os(iOS)
        /// The host a UI test's launch builds over `appDir`, whose keys stay
        /// in an in-memory keychain, so a test never reads or writes the
        /// simulator's keychain, holding the audio session as `make` does.
        /// Every debug iOS bridge has the in-memory keychain (its Bazel
        /// configuration turns on `test-keyring`). It throws as `start` does.
        public static func startWithTestKeyring(
            diagnostics: BridgeDiagnostics,
            appDir: BridgeAppDir
        ) throws -> BridgeHost {
            try BridgeHost.withTestKeyring(
                diagnostics: diagnostics,
                appDir: appDir,
                audioFocus: PlaybackAudioSession()
            )
        }

        /// `startWithTestKeyring`, stopping the process with the reason when
        /// it fails, for a shot's host, which has no screen for the failure.
        public static func withTestKeyring(
            diagnostics: BridgeDiagnostics,
            appDir: BridgeAppDir
        ) -> BridgeHost {
            make {
                try startWithTestKeyring(
                    diagnostics: diagnostics,
                    appDir: appDir
                )
            }
        }
    #endif

    #if DEBUG && os(macOS)
        /// A host over a fresh bae directory in a temporary folder, which
        /// goes when the host does, whose keys stay in an in-memory keychain,
        /// for a shot's attempt, which reads no real library and never the
        /// person's keychain. Only the macOS app's screenshot scenes use it, and every
        /// debug macOS bridge has the in-memory keychain and the temporary
        /// directory.
        public static func inTemporaryFolder() -> BridgeHost {
            make {
                try BridgeHost.withTestKeyring(
                    diagnostics: BaeDiagnostics.disabled(
                        bugReporter: CoreBugReporter()
                    ),
                    appDir: BridgeAppDir.temporary()
                )
            }
        }
    #endif
}
