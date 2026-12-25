import Foundation
import Testing

@testable import BaeKit

/// Telemetry needs the edition and every build value.
@Suite("Telemetry config")
struct BaeDiagnosticsTests {
    /// The Info.plist of a release of bae.
    private let release: [String: Any] = [
        "BaeDatadogSite": "datadog.example",
        "BaeDatadogClientToken": "fixture-token",
        "BaeEnvironment": "production",
        "CFBundleShortVersionString": "0.7",
        "BaeGitCommit": "abc1234",
    ]

    @Test("a release of bae sends telemetry with its build values")
    func aReleaseOfBaeSendsTelemetry() throws {
        var warnings: [String] = []

        let telemetry = BaeDiagnostics.bridgeConfig(
            source: "macos",
            edition: .bae,
            info: release,
            warn: { warnings.append($0) }
        )

        guard case .enabled(let config) = telemetry else {
            Issue.record("a release of bae sends no telemetry")
            return
        }
        #expect(config.datadogSite == "datadog.example")
        #expect(config.clientToken == "fixture-token")
        #expect(config.source == "macos")
        #expect(config.app.service == "bae")
        #expect(config.app.environment == "production")
        #expect(config.app.appVersion == "0.7")
        #expect(config.app.edition == "bae")
        #expect(config.app.gitCommit == "abc1234")
        #expect(warnings.isEmpty)
    }

    @Test("baeium and a development build send no telemetry")
    func baeiumAndADevelopmentBuildSendNoTelemetry() {
        var warnings: [String] = []

        let baeium = BaeDiagnostics.bridgeConfig(
            source: "macos",
            edition: .baeium,
            info: release,
            warn: { warnings.append($0) }
        )
        #expect(baeium == .disabled)
        #expect(warnings.isEmpty)

        // A build with no stamps leaves each stamped key empty.
        let development = BaeDiagnostics.bridgeConfig(
            source: "macos",
            edition: .bae,
            info: ["CFBundleShortVersionString": "0.7"],
            warn: { warnings.append($0) }
        )
        #expect(development == .disabled)
    }

    @Test("a release warns which values it lacks")
    func aReleaseNamesTheTelemetryStampsItLacks() {
        var warnings: [String] = []
        var info = release
        info["BaeDatadogSite"] = "$(BAE_DATADOG_SITE)"
        info["BaeDatadogClientToken"] = nil

        let telemetry = BaeDiagnostics.bridgeConfig(
            source: "macos",
            edition: .bae,
            info: info,
            warn: { warnings.append($0) }
        )

        #expect(telemetry == .disabled)
        #expect(
            warnings == [
                "Telemetry disabled: not configured at build time "
                    + "(missing BaeDatadogSite, BaeDatadogClientToken)."
            ]
        )
    }

    @Test("a value the build did not set reads as absent")
    func aStampTheBuildDidNotSetIsAbsent() {
        let info = ["empty": "", "placeholder": "$(BAE_GIT_COMMIT)"]

        #expect(BuildInfo.infoString("empty", in: info) == nil)
        #expect(BuildInfo.infoString("placeholder", in: info) == nil)
        #expect(BuildInfo.infoString("absent", in: info) == nil)
    }
}
