import BaeKit
import BaeKitViews
import FakeCore
import IosComponents
import IosLibrary
import ScratchDefaults
import ShownClock
import SwiftUI
import XCTest

@testable import IosServices
@testable import IosSession

extension HostedScreen {
    /// A screen over the open library's services and session alerts, with
    /// what the open library installs over its screens and their sheets,
    /// `playbackScreens` among them.
    static func fakeView(
        _ root: some View,
        in library: FakeLibrary,
        playbackScreens: PlaybackScreens = PlaybackScreens(),
        openURL: (@MainActor (URL) -> Void)? = nil,
        debounceClock: (any Clock<Duration>)? = nil,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        try await shownOnFakeLibrary(
            OpenLibraryView(
                service: library.service,
                playbackScreens: playbackScreens,
                content: root.overlay { SessionAlertContainer() }
            ),
            in: library,
            customize: environment(openURL: openURL, debounceClock: debounceClock),
            for: test
        )
    }

    /// `sheet` presented over an empty screen of the open library, as a
    /// screen presents its sheet, with no menu to open it.
    static func fakeSheet(
        _ sheet: some View,
        in library: FakeLibrary,
        openURL: (@MainActor (URL) -> Void)? = nil,
        debounceClock: (any Clock<Duration>)? = nil,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        try await fakeView(
            PresentedSheet(sheet: sheet),
            in: library,
            openURL: openURL,
            debounceClock: debounceClock,
            for: test
        )
    }

    /// The open library over the fake core on its `view`, with `route`'s
    /// screen pushed over it when given, once the screen shows `query`;
    /// closed when `test` ends.
    static func fakeLibrary(
        _ library: FakeLibrary,
        on view: LibraryView = .albums,
        opening route: LibraryRoute? = nil,
        showing query: HostedQuery,
        openURL: (@MainActor (URL) -> Void)? = nil,
        debounceClock: (any Clock<Duration>)? = nil,
        dayClock: DayClock? = nil,
        clock: ShownClock? = nil,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        let browse = LibraryBrowse()
        browse.view = view
        let screen = try await shownOnFakeLibrary(
            LibraryOpenScreen(
                service: library.service,
                animatesFullPlayer: false,
                browse: browse,
                opening: route.map { [$0] } ?? []
            ),
            in: library,
            customize: environment(
                openURL: openURL,
                debounceClock: debounceClock,
                dayClock: dayClock,
                clock: clock
            ),
            for: test
        )
        try await screen.untilSettled("\(query) to show") {
            screen.find(query) != nil
        }
        try await screen.untilSettled()
        return screen
    }

    /// Gives the fake library a window and device preferences for this case.
    static func shownOnFakeLibrary(
        _ root: some View,
        in library: FakeLibrary,
        customize: @escaping (AnyView) -> AnyView = { $0 },
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        let defaults = ScratchDefaults()
        test.addTeardownBlock { @MainActor in library.service.deactivateMediaControls() }
        return try await shown(
            root,
            fake: library.line,
            defaults: defaults,
            installed: {
                customize(
                    AnyView(HostedApp.installed($0, over: library.host).defaultAppStorage(defaults))
                )
            },
            for: test
        )
    }
}

/// `content` with what the open library `service` installs over its screens
/// and their sheets (`SheetEnvironment.libraryOpen`).
private struct OpenLibraryView<Content: View>: View {
    let service: IosServices.AppService
    let playbackScreens: PlaybackScreens
    let content: Content

    @Environment(\.sheetEnvironment)
    private var sheetEnvironment

    var body: some View {
        sheetEnvironment.libraryOpen(service: service, playbackScreens: playbackScreens)
            .install(content.coveredByScreenCovers())
    }
}

/// An empty screen that presents `sheet` from its first appearance until
/// the sheet closes.
private struct PresentedSheet<Sheet: View>: View {
    let sheet: Sheet

    @State
    private var isPresented = true

    var body: some View {
        Color.clear.environmentSheet(isPresented: $isPresented) { sheet }
    }
}
