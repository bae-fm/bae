import AppKit
import ApplicationServices
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import MacComponents
@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
@Suite(.serialized)
struct AppearanceSettingsTabTests {
    private static let size = NSSize(width: 520, height: 460)

    @Test(
        "A Detail choice follows the library's write",
        arguments: [false, true]
    )
    func clickingChangesDetail(refuses: Bool) async throws {
        if refuses {
            try await refusedDetail()
        }
        else {
            try await savedDetail()
        }
    }

    private func savedDetail() async throws {
        let counter = ViewWorkCounter()
        try await AppHostedWindow.with(
            AppearanceSettingsTab().environment(\.viewWorkCounter, counter),
            in: .stores,
            size: Self.size
        ) { window, host in
            let service = try await GridHost.service()
            let target = service.mainAppMenuTarget
            try await AppHostedWindow.putOnDisplay(window)
            let original = target.configStore.config.albumHeadDetail
            let next: BridgeAlbumHeadDetail = original == .less ? .more : .less
            try await Wait.untilSettled(
                "Appearance to show the current Detail setting",
                window: window,
                core: service
            ) {
                let selected = detailRadio(original, in: host)
                return selected?.isAccessibilitySelected() == true
                    && detailRadio(next, in: host) != nil
            }
            let point = try detailClickPoint(next, host: host, window: window)

            do {
                try await CountedInteraction.run(
                    "a click on the Detail setting",
                    counter: counter,
                    core: service
                ) {
                    try HostedInput.click(at: point, in: window)
                    try await Wait.untilSettled(
                        "Appearance to show the saved Detail setting",
                        window: window,
                        core: service
                    ) {
                        let selected = detailRadio(next, in: host)
                        return target.configStore.config.albumHeadDetail == next
                            && selected?.isAccessibilitySelected() == true
                    }
                }
                expectWorkWithinBudget(counter)
            }
            catch {
                Issue.record(error)
            }
            try await target.library.setAlbumHeadDetail(original)
            try await Wait.until("the original Detail setting") {
                target.configStore.config.albumHeadDetail == original
            }
        }
    }

    /// The test removes its own library while retaining the bridge handle.
    /// A later preferences write reaches core, which refuses it because
    /// its store has closed.
    private func refusedDetail() async throws {
        let testHost = TestHost.make()
        let opened = try await testHost.createLibrary(
            name: "Detail Test",
            creatorName: "Test Person",
            deviceName: "Test Device",
            setup: BridgeLibrarySetup(host: testHost)
        )
        let handle = try await DetachedWork.run {
            try opened.open(restorePlayback: false)
        }
        do {
            let configStore = ConfigStore(
                config: Config(bridge: try await handle.settings().getConfig()),
                saving: try await handle.settings().getSaving(),
                recorded: try await handle.settings().getRecordedStorage()
            )
            switch try await handle.removeLibrary(closing: nil) {
            case .removed:
                try await checkRefusedDetail(
                    library: Library(handle: handle, holding: nil),
                    configStore: configStore
                )
            case .unfinished(let removal):
                Issue.record(removal.error)
            }
        }
        catch {
            Issue.record(error)
        }
        try await close(handle)
    }

    private func close(_ handle: AppHandle) async throws {
        try await DetachedWork.run {
            try handle.closeLibrary(closing: nil)
        }
    }

    private func checkRefusedDetail(
        library: Library,
        configStore: ConfigStore
    ) async throws {
        let gate = FetchGate()
        let waitingLibrary = Library(
            setAlbumHeadDetail: { detail in
                await gate.pass()
                try await library.setAlbumHeadDetail(detail)
            }
        )
        let uiStore = UiStore()
        let modals = ModalWindows(bugReporter: BugReports.recording())
        let counter = ViewWorkCounter()
        try await withSettings(
            decorate: { settings in
                settings
                    .environment(configStore)
                    .environment(waitingLibrary)
                    .environment(uiStore)
                    .modalWindows(modals)
                    .environment(\.viewWorkCounter, counter)
            },
            body: { window, host in
                let original = configStore.config.albumHeadDetail
                let next: BridgeAlbumHeadDetail =
                    original == .less ? .more : .less
                try await Wait.untilSettled(window: window, core: nil) {
                    detailRadio(next, in: host) != nil
                }
                let point = try detailClickPoint(
                    next,
                    host: host,
                    window: window
                )
                do {
                    try await CountedInteraction.run(
                        "a click on the Detail setting a refused write waits on",
                        counter: counter,
                        core: nil
                    ) {
                        try HostedInput.click(at: point, in: window)
                        // The library's reads never answer, so only the window's
                        // own layout is waited for.
                        try await Wait.untilLaidOut(host) {
                            detailRadio(next, in: host)?
                                .isAccessibilitySelected() == true
                        }
                    }
                    #expect(configStore.config.albumHeadDetail == original)
                }
                catch {
                    await gate.open()
                    throw error
                }
                await gate.open()

                #expect(uiStore.error(in: .settings) == nil)
                try await waitUntilRestored(
                    original,
                    window: window,
                    host: host
                )
                expectWorkWithinBudget(counter)
                try await dismissAlert(uiStore: uiStore, window: window)
            }
        )
    }

    /// Wait until Appearance shows `original` again and the failure's alert
    /// is a sheet on `window`.
    private func waitUntilRestored(
        _ original: BridgeAlbumHeadDetail,
        window: NSWindow,
        host: NSView
    ) async throws {
        try await Wait.untilSettled(
            "Appearance to restore the saved Detail setting and report the failure",
            window: window,
            core: nil
        ) {
            detailRadio(original, in: host)?.isAccessibilitySelected() == true
                && window.attachedSheet != nil
        }
    }

    private func dismissAlert(uiStore: UiStore, window: NSWindow) async throws {
        let shown = try #require(uiStore.error(in: .settings))
        uiStore.dismissError(shown.id)
        try await SnapshotTestSupport.untilSheet(on: window, attached: false)
    }
}
