import Foundation
import OSLog

private let logger = Logger.bae("BaeDiagnostics")

/// Builds the Datadog telemetry config and constructs the process-lifetime
/// telemetry sink the app holds for its whole run. The sink is built once at
/// startup (from compiled-in values only) and required by `BridgeHost`, so
/// telemetry exists before anything that could fail. Local logging
/// stays in `BaeLogger` (OSLog); only the typed config here, and the typed
/// events the core emits, ever reach Datadog.
public enum BaeDiagnostics {
    /// Construct the telemetry sink and install the core's tracing subscriber.
    /// Call once at startup, before `BaeHost.make`.
    /// Infallible: the core falls back to the no-op sink (with a local error
    /// log) rather than let telemetry setup block a launch.
    public static func configure(
        source: String,
        edition: AppEdition,
        bugReporter: any BridgeBugReporter
    ) -> BridgeDiagnostics {
        configureDiagnostics(
            config: bridgeConfig(source: source, edition: edition),
            bugReporter: bugReporter
        )
    }

    #if DEBUG
        /// A sink that ships no telemetry, for shots and tests. The bugs
        /// core finds go to `bugReporter`.
        public static func disabled(
            bugReporter: any BridgeBugReporter
        ) -> BridgeDiagnostics {
            configureDiagnostics(
                config: .disabled,
                bugReporter: bugReporter
            )
        }
    #endif

    /// The telemetry config that the values in `info`, the app's Info.plist,
    /// make. The bae edition with a value missing turns telemetry off and
    /// `warn`s naming each one.
    static func bridgeConfig(
        source: String,
        edition: AppEdition,
        info: [String: Any]? = Bundle.main.infoDictionary,
        warn: (String) -> Void = { logger.warning($0) }
    ) -> BridgeDiagnosticsConfig {
        // The baeium edition ships without telemetry by design.
        guard edition == .bae else { return .disabled }
        let datadogSite = BuildInfo.infoString("BaeDatadogSite", in: info)
        let clientToken = BuildInfo.infoString(
            "BaeDatadogClientToken",
            in: info
        )
        let environment = BuildInfo.infoString("BaeEnvironment", in: info)
        let appVersion = BuildInfo.infoString(
            "CFBundleShortVersionString",
            in: info
        )
        let gitCommit = BuildInfo.infoString("BaeGitCommit", in: info)
        guard let datadogSite, let clientToken, let environment,
            let appVersion, let gitCommit
        else {
            let missing = [
                ("BaeDatadogSite", datadogSite),
                ("BaeDatadogClientToken", clientToken),
                ("BaeEnvironment", environment),
                ("CFBundleShortVersionString", appVersion),
                ("BaeGitCommit", gitCommit),
            ]
            .filter { $0.1 == nil }
            .map(\.0)
            warn(
                "Telemetry disabled: not configured at build time "
                    + "(missing \(missing.joined(separator: ", ")))."
            )
            return .disabled
        }

        return .enabled(
            config: BridgeDatadogDiagnosticsConfig(
                datadogSite: datadogSite,
                clientToken: clientToken,
                source: source,
                app: BridgeAppDiagnosticMetadata(
                    service: "bae",
                    environment: environment,
                    appVersion: appVersion,
                    edition: edition.rawValue,
                    gitCommit: gitCommit
                )
            )
        )
    }
}
