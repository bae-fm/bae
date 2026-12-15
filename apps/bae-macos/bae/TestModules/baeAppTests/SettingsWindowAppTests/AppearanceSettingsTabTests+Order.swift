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

extension AppearanceSettingsTabTests {
    /// The Settings window a test drives, with the view-work counter of its
    /// interactions and the app service whose library it writes.
    private struct DetailWindow {
        let window: NSWindow
        let host: NSView
        let counter: ViewWorkCounter
        let service: bae.AppService
    }

    @Test("Detail saves both choices in order after leaving Appearance")
    func aChoiceSavesAfterLeaving() async throws {
        let service = try await GridHost.service()
        let target = service.mainAppMenuTarget
        let original = target.configStore.config.albumHeadDetail
        let other: BridgeAlbumHeadDetail = original == .less ? .more : .less
        let called = Recorded<[BridgeAlbumHeadDetail]>([])
        let saved = Recorded<[BridgeAlbumHeadDetail]>([])
        let gate = FetchGate()
        let library = Self.recordingLibrary(
            target.library,
            holding: other,
            at: gate,
            called: called,
            saved: saved
        )
        let counter = ViewWorkCounter()
        try await withSettings(
            decorate: { settings in
                settings
                    .environment(library)
                    .environment(\.viewWorkCounter, counter)
            },
            body: { window, host in
                let settings = DetailWindow(
                    window: window,
                    host: host,
                    counter: counter,
                    service: service
                )
                do {
                    try await chooseBothAndLeave(
                        other,
                        then: original,
                        once: { called.value == [other] },
                        in: settings
                    )
                    // The second write has not started beside the first.
                    #expect(called.value == [other])
                }
                catch {
                    await gate.open()
                    throw error
                }
                await gate.open()
                try await checkSavedInOrder(
                    [other, original],
                    saved: saved,
                    in: settings
                )
            }
        )
    }

    /// Choose `first` and leave Appearance, come back, then choose `second`
    /// and leave again. `once` holds when the first write has started.
    private func chooseBothAndLeave(
        _ first: BridgeAlbumHeadDetail,
        then second: BridgeAlbumHeadDetail,
        once: @MainActor () -> Bool,
        in settings: DetailWindow
    ) async throws {
        let (window, host) = (settings.window, settings.host)
        try await Wait.untilSettled(window: window, core: settings.service) {
            detailRadio(second, in: host)?.isAccessibilitySelected() == true
        }
        try await chooseAndLeave(first, once: once, in: settings)
        try clickPane("Appearance", in: window)
        // The gate holds the first write's answer after it saves.
        try await Wait.untilLaidOut(host) {
            detailRadio(first, in: host)?.isAccessibilitySelected() == true
        }
        try await chooseAndLeave(second, once: { true }, in: settings)
    }

    /// A library whose Detail writes save through `library`, record each call
    /// as it starts and record what they saved. A write of `held` waits at
    /// `gate` after it saves, before it records the save.
    private static func recordingLibrary(
        _ library: Library,
        holding held: BridgeAlbumHeadDetail,
        at gate: FetchGate,
        called: Recorded<[BridgeAlbumHeadDetail]>,
        saved: Recorded<[BridgeAlbumHeadDetail]>
    ) -> Library {
        Library(
            setAlbumHeadDetail: { detail in
                called.change { $0.append(detail) }
                try await library.setAlbumHeadDetail(detail)
                if detail == held {
                    await gate.pass()
                }
                saved.change { $0.append(detail) }
            }
        )
    }

    /// Choose `detail`, wait until it shows as chosen and `once` holds, then
    /// leave Appearance for About.
    private func chooseAndLeave(
        _ detail: BridgeAlbumHeadDetail,
        once: @MainActor () -> Bool,
        in settings: DetailWindow
    ) async throws {
        let (window, host) = (settings.window, settings.host)
        let point = try detailClickPoint(detail, host: host, window: window)
        try await CountedInteraction.run(
            "a click on the Detail setting",
            counter: settings.counter,
            core: nil
        ) {
            try HostedInput.click(at: point, in: window)
            // The stubbed library answers none of the window's reads, so only
            // its layout is waited for.
            try await Wait.untilLaidOut(host) {
                once()
                    && detailRadio(detail, in: host)?.isAccessibilitySelected()
                        == true
            }
        }
        expectWorkWithinBudget(settings.counter)
        try clickPane("About", in: window)
        try await Wait.untilLaidOut(host) {
            detailRadio(detail, in: host) == nil
        }
    }

    /// Wait for the writes to land, check their order, and put the setting
    /// back as it was.
    private func checkSavedInOrder(
        _ expected: [BridgeAlbumHeadDetail],
        saved: Recorded<[BridgeAlbumHeadDetail]>,
        in settings: DetailWindow
    ) async throws {
        let (window, host) = (settings.window, settings.host)
        let target = settings.service.mainAppMenuTarget
        do {
            try await Wait.untilSettled(window: window, core: settings.service)
            {
                !saved.value.isEmpty
                    && target.configStore.config.albumHeadDetail
                        == saved.value.last
            }
            #expect(saved.value == expected)
        }
        catch {
            Issue.record(error)
        }
        let original = try #require(expected.last)
        try await target.library.setAlbumHeadDetail(original)
        try clickPane("Appearance", in: window)
        try await Wait.untilSettled(window: window, core: settings.service) {
            detailRadio(original, in: host)?.isAccessibilitySelected() == true
        }
    }
}
