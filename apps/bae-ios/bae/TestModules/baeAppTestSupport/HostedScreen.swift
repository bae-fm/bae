import BaeKit
import BaeKitViews
import FakeCore
import HostForeground
import IosLibrary
import MenuActivation
import ShownClock
import SwiftUI
import UIKit
import XCTest

@testable import IosApp
@testable import IosServices
@testable import IosSession
@testable import IosWelcome
@testable import ShotsHarness

/// A screen of the started bae, shown in a window of its own over the app's
/// window, with the app's open library: the elements VoiceOver reaches in it
/// and in what it opens, such as its sheets, menus and alerts, and input sent
/// to them. Each read lays the window out first, and each wait reads again
/// at the idle of the main run loop that follows a wake, until what it waits
/// for shows.
@MainActor
final class HostedScreen {
    let window: UIWindow
    /// The window's size, which is the size of the iPhone app's window on a
    /// Mac. A list lays out as many rows as the window is tall, so the
    /// window has one size wherever the app runs, and an interaction's
    /// layout questions keep to one budget.
    private static let windowSize = CGSize(width: 375, height: 667)
    /// What the screen's views count of their SwiftUI work.
    let work = ViewWorkCounter()
    let pendingWork = WindowPendingWork()
    /// What the screens under the top one read and showed.
    var covered = CoveredScreens()
    /// How many calls no counted command made (`OwedAnswers.uncountedCalls`)
    /// before the screen first settled, which the screen made as it showed.
    var uncountedAsShown: Int?
    /// The windows the app had before this one, which show its own screens.
    private let appWindows: [UIWindow]
    /// What AppKit shows of the screen, when the iPhone app runs on a Mac.
    private let appKit: MacAppKit?
    /// The fake core whose answers this screen's wait hands on, one at a
    /// time; nil where the screen reads the started bae's library.
    let fake: OwedAnswers?
    /// Work the session runs between calls to the fake during a library change.
    var libraryChange: (@MainActor () -> String?)?
    /// The device preferences this screen reads and writes, a store of its own
    /// that starts empty; nil where the screen reads the app's own.
    let defaults: UserDefaults?

    /// The started bae's window scene, which the tests open their windows in.
    static var appScene: UIWindowScene {
        guard
            let scene = UIApplication.shared.connectedScenes
                .compactMap({ $0 as? UIWindowScene }).first
        else {
            preconditionFailure("the started bae has a window scene")
        }
        return scene
    }

    private init(
        _ root: some View,
        fake: OwedAnswers?,
        defaults: UserDefaults?,
        foreground: HostForeground,
        installed: (AnyView) -> AnyView
    ) {
        self.fake = fake
        self.defaults = defaults
        let scene = Self.appScene
        appWindows = scene.windows
        appKit =
            ProcessInfo.processInfo.isiOSAppOnMac ? MacAppKit(foreground: foreground) : nil
        window = UIWindow(windowScene: scene)
        window.frame = CGRect(origin: .zero, size: Self.windowSize)
        window.windowLevel = .normal + 1
        window.rootViewController = UIHostingController(
            rootView: installed(AnyView(root.environment(\.viewWorkCounter, work)))
                .environment(\.windowPendingWork, pendingWork)
        )
        window.makeKeyAndVisible()
    }

    /// The open library's screen, as the app shows it once the library is
    /// open, with its full player opening at once, once its grid shows;
    /// closed when `test` ends.
    static func library(for test: HostedTestCase) async throws -> HostedScreen {
        let app = try HostedApp()
        let service = try await app.library()
        let screen = try await library(service, in: app, for: test)
        // The grid's newest tile, the playing album's, shows once the
        // screen's reads have answered, which run its views' bodies again.
        _ = try await screen.element(.button(starting: FixturePlaying.album))
        return screen
    }

    /// The open library over the fake core, as the app shows it once the
    /// library is open, with its full player opening at once, once its grid
    /// shows `album`'s tile; closed when `test` ends. The fake hands on its
    /// first answers as the wait for the grid settles.
    static func fakeLibrary(
        _ library: FakeLibrary,
        showing album: String,
        openURL: (@MainActor (URL) -> Void)? = nil,
        debounceClock: (any Clock<Duration>)? = nil,
        clock: ShownClock? = nil,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        try await fakeLibrary(
            library,
            showing: .button(containing: album),
            openURL: openURL,
            debounceClock: debounceClock,
            clock: clock,
            for: test
        )
    }

    /// Puts `debounceClock`, `openURL`, `dayClock` and `clock`, when given,
    /// in the environment of the open library's root.
    static func environment(
        openURL: (@MainActor (URL) -> Void)?,
        debounceClock: (any Clock<Duration>)?,
        dayClock: DayClock? = nil,
        clock: ShownClock? = nil
    ) -> (AnyView) -> AnyView {
        { root in
            var installed = root
            if let clock {
                installed = AnyView(installed.shownClock(clock))
            }
            if let dayClock {
                installed = AnyView(installed.environment(\.dayClock, dayClock))
            }
            if let debounceClock {
                installed = AnyView(
                    installed.environment(\.debounceClock, DebounceClock(debounceClock))
                )
            }
            if let openURL {
                installed = AnyView(
                    installed.environment(
                        \.openURL,
                        OpenURLAction { url in
                            openURL(url)
                            return .handled
                        }
                    )
                )
            }
            return installed
        }
    }

    /// The app's root view over the fake session; closed when `test` ends.
    /// The app counts as settled only while the session finds, opens or
    /// closes no library.
    static func fakeSession(
        _ session: FakeSession,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        let screen = try await shown(
            session.view,
            fake: session.line,
            installed: { $0 },
            for: test
        )
        test.addTeardownBlock { await session.close() }
        screen.libraryChange = { [holder = session.holder] in
            switch holder.screen {
            case .loading(.findingLibraries): "the session is finding libraries"
            case .loading(.opening), .opening: "the session is opening a library"
            case .closing: "the session is closing a library"
            default: nil
            }
        }
        return screen
    }

    /// The app's root view over the fake session, once the library it opens
    /// shows `album`'s tile; closed when `test` ends. The fake hands on its
    /// first answers as the wait for the grid settles.
    static func fakeSession(
        _ session: FakeSession,
        showing album: String,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        let screen = try await fakeSession(session, for: test)
        try await screen.untilSettled("the grid to show \(album)") {
            screen.find(.button(containing: album)) != nil
        }
        return screen
    }

    /// `root` alone, with what the app's root view installs over every
    /// screen, over a fake host that owes nothing; closed when `test` ends.
    static func viewOnFakeHost(
        _ root: some View,
        over host: FakeBridgeHost = FakeBridgeHost(),
        openURL: (@MainActor (URL) -> Void)? = nil,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        return try await shown(
            root,
            fake: host.line,
            installed: {
                let root = environment(openURL: openURL, debounceClock: nil)($0)
                return AnyView(HostedApp.installed(root, over: host))
            },
            for: test
        )
    }

    /// The welcome with the fake host's libraries and no camera.
    static func welcome(
        over host: FakeBridgeHost,
        onLibraryReady: @escaping @MainActor (OpenedLibrary, BridgeError?) -> Void = { _, _ in },
        openURL: (@MainActor (URL) -> Void)? = nil,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        let screen = try await viewOnFakeHost(
            WelcomeListingsScope {
                WelcomeScreen(
                    takeRemovalRequest: { nil },
                    onLibraryReady: onLibraryReady,
                    onOpen: { _ in },
                    onFilesRemain: { _ in },
                    findCamera: { nil }
                )
            },
            over: host,
            openURL: openURL,
            for: test
        )
        try await screen.untilSettled("the welcome to list its library")
        return screen
    }

    static func library(
        _ service: IosServices.AppService,
        in app: HostedApp,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        try await shown(
            LibraryOpenScreen(service: service, animatesFullPlayer: false, browse: LibraryBrowse()),
            installed: { AnyView(app.installed($0)) },
            for: test
        )
    }

    static func shown(
        _ root: some View,
        fake: OwedAnswers? = nil,
        defaults: UserDefaults? = nil,
        installed: @escaping (AnyView) -> AnyView,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        let screen = HostedScreen(
            root,
            fake: fake,
            defaults: defaults,
            foreground: try test.foregroundSession(),
            installed: installed
        )
        test.addTeardownBlock { try await screen.close() }
        return screen
    }

    /// Takes the window down, with what it presents and any AppKit menu that
    /// shows (`MacAppKit`).
    private func close() async throws {
        // SwiftUI can schedule appearance tasks as UIKit removes the window.
        pendingWork.close()
        defer {
            window.endEditing(true)
            window.rootViewController?.dismiss(animated: false)
            window.isHidden = true
            window.rootViewController = nil
            fake?.close { message in XCTFail(message) }
        }
        try await appKit?.closeMenus()
        try fake?.checkForFailure()
        expectCounted()
    }

    /// Fails the test when a call that the fake core took after the screen
    /// first settled came from no counted command (`UnansweredCommand`): a
    /// wait can find the app settled while such a call is on its way. The
    /// calls that are no command are left out (`OwedAnswers.uncountedCalls`).
    private func expectCounted() {
        guard let fake, let uncountedAsShown else { return }
        XCTAssertEqual(
            Array(fake.uncountedCalls.all.dropFirst(uncountedAsShown)),
            [],
            "no counted command made these calls"
        )
    }

    private var visibleTestWindows: [UIWindow] {
        (window.windowScene?.windows ?? [window])
            .filter { candidate in
                !candidate.isHidden && !appWindows.contains { $0 === candidate }
            }
    }
}

extension HostedScreen {
    /// Every element VoiceOver reaches now, in its reading order: what
    /// AppKit shows on a Mac first (`MacAppKit`), then the windows over this
    /// one, such as a menu's, then this one's.
    var elements: [HostedElement] {
        window.layoutIfNeeded()
        let shown = visibleTestWindows.sorted { $0.windowLevel > $1.windowLevel }
        return
            ((appKit?.elements(menus: menus) ?? [])
            + shown.flatMap(Self.reached(below:)))
            .map(HostedElement.init)
    }

    /// The elements VoiceOver reaches below `view`, in its reading order:
    /// none, with the test failed, when the walk cannot read them, such as
    /// a text whose Links rotor gives a link with no element.
    static func reached(below view: UIView) -> [NSObject] {
        do {
            return try ShotVoiceOver.reached(below: view)
        }
        catch {
            XCTFail("\(error)")
            return []
        }
    }

    /// The first element `query` matches now, if any.
    func find(_ query: HostedQuery) -> HostedElement? {
        elements.first(where: query.matches)
    }

    /// Every element `query` matches now.
    func all(_ query: HostedQuery) -> [HostedElement] {
        elements.filter(query.matches)
    }

    /// The first element `query` matches, once one shows.
    func element(
        _ query: HostedQuery,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws -> HostedElement {
        try await wait(for: "\(query) to show", file: file, line: line) {
            find(query) != nil
        }
        guard let element = find(query) else {
            preconditionFailure("the wait ended once the element showed")
        }
        return element
    }

    /// Returns once nothing `query` matches shows.
    func gone(
        _ query: HostedQuery,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        try await wait(for: "\(query) to go", file: file, line: line) {
            find(query) == nil
        }
    }

    /// Returns once `condition` holds of what shows, read at once and then at
    /// each idle of the main run loop after something woke it; fails naming
    /// `what`, with every label that shows, when it never does.
    func wait(
        for what: String,
        file: StaticString = #filePath,
        line: UInt = #line,
        until condition: @MainActor () throws -> Bool
    ) async throws {
        do {
            try await Wait.untilLaidOut(window, file: file, line: line, condition)
        }
        catch let timedOut as Wait.TimedOut {
            let shown = elements.map { "\($0.label) [\($0.traits.rawValue)]" }
            XCTFail("waited for \(what): \(timedOut); shown: \(shown)", file: file, line: line)
            throw timedOut
        }
    }
}

extension HostedScreen {
    /// Waits for AppKit to start tracking the menu when the app runs on a Mac.
    func waitForMenuTracking(file: StaticString = #filePath, line: UInt = #line) async throws {
        try await appKit?.waitForMenuTracking(file: file, line: line)
    }

    /// Activates the first element `query` matches, once the window's
    /// transitions have ended and one shows, or chooses it when it is a row of
    /// an AppKit menu (`MacMenuRow`), which takes no activation. On a Mac, an
    /// element that opens a menu opens it in a foreground turn (`MacAppKit`).
    func tap(
        _ query: HostedQuery,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        // While a push, a pop or a presentation runs, the window shows the
        // views it leaves and the views it brings, and UIKit presents nothing
        // over a presentation that has not ended.
        try await wait(for: "the screen's transitions to end", file: file, line: line) {
            !isTransitioning
        }
        let shown = try await element(query, file: file, line: line)
        try await activate(shown, file: file, line: line)
    }

    /// Taps as `tap` does, then waits for the app to settle, so that the fake
    /// core's answers to what the tap made reach the screen.
    func settledTap(
        _ query: HostedQuery,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        try await tap(query, file: file, line: line)
        try await untilSettled(file: file, line: line)
    }

    /// Activates `shown`, which an earlier read found, as `tap` does: a
    /// test that counts the activation alone finds the element first.
    func activate(
        _ shown: HostedElement,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        noteScreen()
        if let row = shown.object as? MacMenuRow, let appKit {
            try await row.choose(closingWith: appKit)
        }
        else if shown.opensMenu, let appKit {
            try await appKit.opening("the tap on \(shown.label)", file: file, line: line) {
                try shown.activate(menus: menus)
            }
        }
        else {
            try shown.activate(menus: menus)
        }
    }

    /// Closes the menu that shows, as a tap outside it does: a test that
    /// chooses nothing from a menu closes it.
    func closeMenu() async throws {
        if let appKit {
            try await appKit.closeShownMenu()
        }
        else {
            for menu in menus { menu.dismissMenu() }
        }
    }

    /// The menu interactions of this screen's windows, whose menus a tap
    /// may open.
    var menus: [UIContextMenuInteraction] {
        var found: [UIContextMenuInteraction] = []
        var pending: [UIView] = visibleTestWindows
        while let view = pending.popLast() {
            found.append(
                contentsOf: view.interactions.compactMap { $0 as? UIContextMenuInteraction }
            )
            pending.append(contentsOf: view.subviews)
        }
        return found
    }
}

// Only `HostedScreen.activate` activates an element, so that on a Mac an
// element that opens a menu opens it in a foreground turn.
private extension HostedElement {
    /// Activates the element, as VoiceOver's double tap does: its own
    /// activation, or, for a row of a menu that `menus` shows, which takes
    /// none and which VoiceOver taps, what a tap on the row runs: its
    /// action, or the opening of its submenu.
    func activate(menus: [UIContextMenuInteraction]) throws {
        if object.accessibilityActivate() { return }
        // Only a row of an open menu takes a tap through its menu: asking an
        // interaction with no menu open to change its menu fails.
        guard isMenuRow else { throw Refused(label: label) }
        switch MenuActivation.activate(titled: label, in: menus) {
        case .activated:
            return
        case .missingRow, .unsupportedRow:
            throw Refused(label: label)
        }
    }

    /// Whether the element is a row of an open menu, which UIKit draws in
    /// views of its own context menu's classes, which it makes public under
    /// no name.
    var isMenuRow: Bool {
        var view = object as? UIView
        while let current = view {
            if NSStringFromClass(type(of: current)).contains("ContextMenu") { return true }
            view = current.superview
        }
        return false
    }
}
