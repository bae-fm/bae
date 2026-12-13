import AppKit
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
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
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
        try await AppHostedView.open(
            AppearanceSettingsTab().environment(\.viewWorkCounter, counter),
            size: Self.size
        ) { window, host in
            let service = try await GridHost.service()
            let target = service.mainAppMenuTarget
            try await putOnDisplay(window)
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
                counter.startInteraction()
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
                config: Config(bridge: try await handle.getConfig()),
                saving: try await handle.getSaving(),
                recorded: try await handle.getRecordedStorage()
            )
            switch try await handle.removeLibrary(closing: nil) {
            case .removed:
                try await checkRefusedDetail(
                    library: Library(handle: handle),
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
        let modals = ModalWindows()
        let counter = ViewWorkCounter()
        try await AppHostedView.open(
            AppearanceSettingsTab()
                .environment(configStore)
                .environment(waitingLibrary)
                .environment(uiStore)
                .errorAlert(uiStore, in: .settings)
                .modalWindows(modals)
                .environment(\.viewWorkCounter, counter),
            size: Self.size
        ) { window, host in
            window.identifier = ErrorAlertWindow.settings.identifier
            try await putOnDisplay(window)
            let original = configStore.config.albumHeadDetail
            let next: BridgeAlbumHeadDetail = original == .less ? .more : .less
            try await Wait.untilSettled(window: window, core: nil) {
                detailRadio(next, in: host) != nil
            }
            let point = try detailClickPoint(next, host: host, window: window)
            counter.startInteraction()
            do {
                try HostedInput.click(at: point, in: window)
                try await Wait.untilLaidOut(host) {
                    detailRadio(next, in: host)?.isAccessibilitySelected()
                        == true
                }
                #expect(configStore.config.albumHeadDetail == original)
            }
            catch {
                await gate.open()
                throw error
            }
            await gate.open()

            try await Wait.untilSettled(
                "Appearance to restore the saved Detail setting and report the failure",
                window: window,
                core: nil
            ) {
                let selected = detailRadio(original, in: host)
                return selected?.isAccessibilitySelected() == true
                    && modals.panels.contains {
                        $0.isVisible && modals.parent(of: $0) === window
                    }
            }
            expectWorkWithinBudget(counter)
            if let shown = uiStore.error(in: .settings) {
                uiStore.dismissError(shown.id)
            }
        }
    }

    private func putOnDisplay(_ window: NSWindow) async throws {
        let display = try await GridHost.display()
        let area = try display.visibleFrame()
        window.setFrameTopLeftPoint(NSPoint(x: area.minX, y: area.maxY))
    }

    private func detailClickPoint(
        _ detail: BridgeAlbumHeadDetail,
        host: NSView,
        window: NSWindow
    ) throws -> NSPoint {
        let radio = try #require(detailRadio(detail, in: host))
        let frame = window.convertFromScreen(radio.accessibilityFrame())
        try #require(!frame.isEmpty)
        #expect(!radio.isAccessibilitySelected())
        return NSPoint(x: frame.midX, y: frame.midY)
    }

    private func expectWorkWithinBudget(_ counter: ViewWorkCounter) {
        let over = WorkBudgets.overBudget(.changeAlbumDetail, counter: counter)
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    private func detailRadio(_ detail: BridgeAlbumHeadDetail, in host: NSView)
        -> NSAccessibilityElement?
    {
        SnapshotTestSupport.descendants(of: host)
            .compactMap { $0 as? MacRadioGroupAccessibility.RadioGroupView }
            .first { $0.accessibilityLabel() == "Detail" }?
            .accessibilityChildren()?
            .compactMap { $0 as? NSAccessibilityElement }
            .first { $0.accessibilityLabel() == detail.title }
    }
}
