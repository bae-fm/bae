import SwiftUI
import UIKit
import XCTest

@testable import bae

/// A screen of the started bae, shown in a window of its own over the app's
/// window, with the app's open library: the elements VoiceOver reaches in it
/// and in what it opens, such as its sheets, menus and alerts, and input sent
/// to them. Each read lays the window out first, and each wait reads again
/// at each idle of the main run loop until what it waits for shows.
@MainActor
final class HostedScreen {
    let window: UIWindow
    /// What the screen's views count of their bodies' runs.
    let work = SwiftUIWorkLog()
    /// The windows the app had before this one, which show its own screens.
    private let appWindows: [UIWindow]

    private init(_ root: some View) {
        guard
            let scene = UIApplication.shared.connectedScenes
                .compactMap({ $0 as? UIWindowScene }).first
        else {
            preconditionFailure("the started bae has a window scene")
        }
        appWindows = scene.windows
        window = UIWindow(windowScene: scene)
        window.windowLevel = .normal + 1
        window.rootViewController = UIHostingController(
            rootView: HostedApp.installed(root.environment(\.swiftUIWork, work))
        )
        window.makeKeyAndVisible()
    }

    /// The open library's screen, as the app shows it once the library is
    /// open, with its full player opening at once; closed when `test` ends.
    static func library(for test: XCTestCase) async throws -> HostedScreen {
        let service = try await HostedApp.library()
        return shown(
            LibraryOpenScreen(service: service, animatesFullPlayer: false),
            for: test
        )
    }

    /// The welcome, as the app shows it while no library is open; closed
    /// when `test` ends.
    static func welcome(for test: XCTestCase) async throws -> HostedScreen {
        _ = try await HostedApp.library()
        return shown(
            WelcomeScreen(
                takeRemovalRequest: { nil },
                onLibraryReady: { _, _ in },
                onOpen: { _ in },
                onFilesRemain: { _ in }
            ),
            for: test
        )
    }

    private static func shown(_ root: some View, for test: XCTestCase) -> HostedScreen {
        let screen = HostedScreen(root)
        test.addTeardownBlock { await screen.close() }
        return screen
    }

    /// Takes the window down, with what it presents.
    private func close() {
        window.rootViewController?.dismiss(animated: false)
        window.isHidden = true
        window.rootViewController = nil
    }

    // MARK: - Reading

    /// Every element VoiceOver reaches now, in its reading order: the
    /// windows over this one first, such as a menu's, then this one's.
    var elements: [HostedElement] {
        window.layoutIfNeeded()
        let shown =
            (window.windowScene?.windows ?? [window])
            .filter { candidate in
                !candidate.isHidden && !appWindows.contains { $0 === candidate }
            }
            .sorted { $0.windowLevel > $1.windowLevel }
        return shown.flatMap { Self.reached(below: $0) }.map(HostedElement.init)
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
    /// each idle of the main run loop; fails naming `what`, with every label
    /// that shows, when it never does.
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

    /// How many times the screen's views ran the body of `kind`, once no
    /// push, pop or presentation runs and the count reads the same at two
    /// idles of the main run loop in a row: the runs that what came before
    /// started have all come.
    func settledCount(
        of kind: SwiftUIWork,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws -> Int {
        try await wait(for: "the screen's transitions to end", file: file, line: line) {
            !isTransitioning
        }
        try await Wait.untilSteady(file: file, line: line) { self.work.count(kind) }
        return work.count(kind)
    }

    /// Whether a view controller of the window runs a push, a pop or a
    /// presentation.
    private var isTransitioning: Bool {
        var pending = [window.rootViewController].compactMap { $0 }
        while let controller = pending.popLast() {
            if controller.transitionCoordinator != nil { return true }
            pending.append(contentsOf: controller.children)
            if let presented = controller.presentedViewController {
                pending.append(presented)
            }
        }
        return false
    }

    // MARK: - Activating

    /// Activates the first element `query` matches, once one shows.
    func tap(
        _ query: HostedQuery,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        try await element(query, file: file, line: line).activate(menus: menus)
    }

    /// The menu interactions of this screen's windows, whose menus a tap
    /// may open.
    var menus: [UIContextMenuInteraction] {
        var found: [UIContextMenuInteraction] = []
        var pending: [UIView] =
            window.windowScene?.windows
            .filter { candidate in
                !appWindows.contains { $0 === candidate }
            } ?? [window]
        while let view = pending.popLast() {
            found.append(
                contentsOf: view.interactions.compactMap { $0 as? UIContextMenuInteraction }
            )
            pending.append(contentsOf: view.subviews)
        }
        return found
    }

    // MARK: - The accessibility tree

    /// What VoiceOver reaches at `object`, as the shots host reads it
    /// (`ShotVoiceOver`): nothing when it is hidden, itself when it is an
    /// element, else what it contains.
    private static func reached(below object: NSObject) -> [NSObject] {
        if object.accessibilityElementsHidden { return [] }
        if let view = object as? UIView, view.isHidden || view.alpha == 0 {
            return []
        }
        if object.isAccessibilityElement { return [object] }
        return contents(of: object).flatMap(reached(below:))
    }

    private static func contents(of object: NSObject) -> [NSObject] {
        if let elements = object.accessibilityElements, !elements.isEmpty {
            return elements.compactMap { $0 as? NSObject }
        }
        let count = object.accessibilityElementCount()
        if count != NSNotFound, count > 0 {
            return (0..<count).compactMap { object.accessibilityElement(at: $0) as? NSObject }
        }
        return (object as? UIView)?.subviews ?? []
    }
}
