import AppKit
import BaeKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport

/// Covers the `AppDelegate` transitions that don't require a live library.
/// Opening or forgetting a library goes through the global `initApp` bridge
/// and a real opened core's `close`, which a unit test can't stand up; the
/// removal semantics — deleting the data directory, active pointer, and every
/// keyring entry once the library is closed, and refusing while it is open —
/// are covered by the core's and bae-bridge's lifecycle tests.
@MainActor
@Suite("AppDelegate")
struct AppDelegateTests {
    @Test("already regular application keeps its activation policy")
    func alreadyRegularApplicationKeepsPolicy() {
        let application = FakeActivationPolicyApplication(
            policy: .regular,
            transitionResult: false
        )

        AppDelegate.adoptActivationPolicyIfNeeded(.regular, application)

        #expect(application.requestedPolicies.isEmpty)
    }

    @Test("hidden application adopts the regular activation policy")
    func hiddenApplicationAdoptsRegularPolicy() {
        let application = FakeActivationPolicyApplication(
            policy: .accessory,
            transitionResult: true
        )

        AppDelegate.adoptActivationPolicyIfNeeded(.regular, application)

        #expect(application.requestedPolicies == [.regular])
    }

    @Test("preview host does not construct application services")
    func previewHostIsInert() {
        var serviceConstructionCount = 0
        let application = FakeActivationPolicyApplication(
            policy: .accessory,
            transitionResult: true
        )
        let runtime = AppRuntime(
            environment: ["XCODE_RUNNING_FOR_PREVIEWS": "1"]
        )

        let delegate = AppDelegate(
            runtime: runtime,
            makeApplicationServices: { coreReporter, bugReports in
                serviceConstructionCount += 1
                return ApplicationServices(
                    coreReporter: coreReporter,
                    bugReports: bugReports
                )
            }
        )
        delegate.applicationWillFinishLaunching(
            Notification(
                name: NSApplication.willFinishLaunchingNotification,
                object: application
            )
        )

        #expect(runtime == .preview)
        #expect(serviceConstructionCount == 0)
        #expect(delegate.applicationServices == nil)
        #expect(application.requestedPolicies.isEmpty)
    }

    @Test("a UI test's launch skips preparing the text reading")
    func uiTestLaunchSkipsTextReadingPreparation() {
        #expect(
            !AppRuntime.preparesTextReading(
                environment: ["BAE_UI_TESTING": "1"]
            )
        )
        #expect(AppRuntime.preparesTextReading(environment: [:]))
    }

    /// A test host launches as a background-only app, which macOS never
    /// activates, and becomes an accessory app once launched.
    @Test(
        "a test host adopts the accessory policy once launched, and none before"
    )
    func testHostAdoptsAccessoryPolicyOnceLaunched() {
        let application = FakeActivationPolicyApplication(
            policy: .prohibited,
            transitionResult: true
        )
        let delegate = AppDelegate(runtime: .testHost)

        delegate.prepareApplicationForLaunch(application)
        #expect(application.requestedPolicies.isEmpty)

        delegate.adoptLaunchedActivationPolicy(application)
        #expect(application.requestedPolicies == [.accessory])
    }

    /// The installed app's delegate starts the app's services, which a test
    /// host already runs, so the test reads the runtime's policy alone.
    @Test("the installed application adopts the regular activation policy")
    func applicationAdoptsRegularPolicy() {
        #expect(AppRuntime.application.activationPolicy == .regular)
    }

    /// The process ends once `applicationWillTerminate` returns, so the
    /// telemetry still buffered goes out there.
    @Test("a quit sends the buffered telemetry")
    func quitSendsBufferedTelemetry() {
        let host = FakeBridgeHost()
        defer { host.line.close() }
        let delegate = delegate(over: host)

        delegate.applicationWillTerminate(
            Notification(name: NSApplication.willTerminateNotification)
        )

        #expect(host.line.calls.all.map(\.name) == ["flushTelemetry"])
    }

    /// An offline Mac still quits: the failed send is logged, and the method
    /// returns.
    @Test("a quit goes on when the telemetry does not go out")
    func quitGoesOnWhenTelemetryStaysUnsent() throws {
        let host = FakeBridgeHost()
        defer { host.line.close() }
        let delegate = delegate(over: host)
        let diagnostics = try #require(
            delegate.requiredApplicationServices.diagnostics
                as? FakeBridgeDiagnostics
        )
        diagnostics.flushError.change {
            $0 = .Diagnostic(
                category: .internal,
                detail: "diagnostics events left unsent: 3"
            )
        }

        delegate.applicationWillTerminate(
            Notification(name: NSApplication.willTerminateNotification)
        )

        #expect(host.line.calls.all.map(\.name) == ["flushTelemetry"])
    }

    /// An open that stopped on a reset or restore left partway lands on the
    /// one call that finishes it, never the other.
    @Test("an unfinished replacement opens the call that finishes it")
    func unfinishedReplacementLandsOnItsCall() {
        let restore = AppScreen.recovering(
            libraryId: "lib-01",
            from: BridgeOpenError.RestoreUnfinished(
                error: .Diagnostic(
                    category: .replacementUnfinished(by: .restore),
                    detail: "restore_device"
                )
            )
        )
        guard case .restoreUnfinished(let restoring) = restore else {
            Issue.record(
                "an unfinished restore lands on \(String(describing: restore))"
            )
            return
        }
        #expect(restoring == "lib-01")

        let reset = AppScreen.recovering(
            libraryId: "lib-02",
            from: BridgeOpenError.ResetUnfinished(
                from: .computer(name: "Studio Mac"),
                error: .Diagnostic(
                    category: .replacementUnfinished(by: .reset),
                    detail: "reset_device"
                )
            )
        )
        guard case .resetUnfinished(let resetting, let from) = reset else {
            Issue.record(
                "an unfinished reset lands on \(String(describing: reset))"
            )
            return
        }
        #expect(resetting == "lib-02")
        #expect(from == .computer(name: "Studio Mac"))
    }

    /// For a damaged copy, bae offers the reset under the library's row, not
    /// on a screen of its own.
    @Test("a failed open with no recovery here lands on none")
    func otherOpenFailuresHaveNoRecovery() {
        #expect(
            AppScreen.recovering(
                libraryId: "lib-01",
                from: BridgeOpenError.ResetOffered(
                    from: .cloud,
                    error: .Diagnostic(
                        category: .databaseDamaged,
                        detail: "damaged database"
                    )
                )
            ) == nil
        )
        #expect(
            AppScreen.recovering(
                libraryId: "lib-01",
                from: BridgeOpenError.Failed(
                    error: .Diagnostic(category: .network, detail: "offline")
                )
            ) == nil
        )
    }

    /// A failed open the person can't recover from here lands home: the
    /// library still open, with the failure over it, or the welcome when
    /// none is.
    @Test("a failed open with nothing to recover lands home")
    func failedOpenLandsHome() {
        let offline = BridgeOpenError.Failed(
            error: .Diagnostic(category: .network, detail: "offline")
        )
        guard
            case .home = AppScreen.afterFailedOpen(
                libraryId: "lib-02",
                from: offline
            )
        else {
            Issue.record("a failed open lands home")
            return
        }
    }

    /// Finishing from the welcome's list, then leaving, returns to the
    /// welcome while no library is open.
    @Test(
        "leaving a finishing screen with no library open returns to the welcome"
    )
    func leavingFinishingReturnsToWelcome() {
        let delegate = AppDelegate(runtime: .testHost)

        delegate.presentFinishing(libraryId: "lib-01", stopped: .restore)
        guard case .restoreUnfinished("lib-01") = delegate.screen else {
            Issue.record("finishing a restore shows \(delegate.screen)")
            return
        }
        delegate.leaveRecovery()

        guard case .home = delegate.screen, !delegate.hasShell else {
            Issue.record("leaving shows \(delegate.screen)")
            return
        }
    }

    /// A host that builds no application services, such as the shots app,
    /// leaves each command that reads them disabled.
    @Test(
        "an inert host disables a command that needs the app's services",
        arguments: ["checkForUpdates:", "showSettingsWindow:"]
    )
    func inertHostDisablesServiceCommand(action: String) throws {
        let menu = try #require(NSApp.mainMenu)
        let delegate = AppDelegate(runtime: .testHost)

        #expect(!delegate.validateMenuItem(try MenuLookup.item(menu, action)))
    }

    /// Cmd+, sent to the Settings item of the app's menu, as AppKit sends a
    /// key press while an inert host is in front, finds the item disabled
    /// and opens no window. The app-hosted tests' own host builds the
    /// services, so the item here sends its action to an inert delegate.
    @Test("Cmd+, in an inert host opens no Settings window")
    func inertHostIgnoresSettingsKey() throws {
        let delegate = AppDelegate(runtime: .testHost)
        let appMenu = try #require(NSApp.mainMenu)
        let settings = try #require(
            try MenuLookup.item(appMenu, "showSettingsWindow:").copy()
                as? NSMenuItem
        )
        settings.target = delegate
        let menu = NSMenu(title: "")
        menu.addItem(settings)
        let press = try #require(
            NSEvent.keyEvent(
                with: .keyDown,
                location: .zero,
                modifierFlags: .command,
                timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: 0,
                context: nil,
                characters: ",",
                charactersIgnoringModifiers: ",",
                isARepeat: false,
                keyCode: 43
            )
        )

        // AppKit counts the press as handled whether or not the item was
        // enabled, so the test reads the item and the window instead.
        _ = menu.performKeyEquivalent(with: press)

        #expect(!settings.isEnabled)
        #expect(delegate.settingsWindow == nil)
    }

    /// The installed app's delegate over `host`, before it shows anything.
    func delegate(
        over host: FakeBridgeHost,
        makeMainWindow: @escaping AppDelegate.MakeMainWindow =
            AppDelegate.primaryWindow
    ) -> AppDelegate {
        let wiring = host.wiring()
        return AppDelegate.overFake(
            host,
            wiring: wiring,
            restoresPlaybackOnLaunch: false,
            scannerCamera: { _ in .unavailable },
            openLocalHandle: wiring.openHandle,
            makeMainWindow: makeMainWindow
        )
    }
}

@MainActor
private final class FakeActivationPolicyApplication:
    ApplicationActivationPolicy
{
    private let policy: NSApplication.ActivationPolicy
    private let transitionResult: Bool
    private(set) var requestedPolicies: [NSApplication.ActivationPolicy] = []

    init(
        policy: NSApplication.ActivationPolicy,
        transitionResult: Bool
    ) {
        self.policy = policy
        self.transitionResult = transitionResult
    }

    func activationPolicy() -> NSApplication.ActivationPolicy {
        policy
    }

    func setActivationPolicy(
        _ activationPolicy: NSApplication.ActivationPolicy
    ) -> Bool {
        requestedPolicies.append(activationPolicy)
        return transitionResult
    }
}
