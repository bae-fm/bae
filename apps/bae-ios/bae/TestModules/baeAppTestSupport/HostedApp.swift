import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import UIKit
import XCTest

@testable import bae
@testable import IosApp
@testable import IosServices
@testable import ShotsHarness

/// The started bae, which a run of these tests is hosted in: the library its
/// launch opened on the run's fixture (apps/bae-ios/hosted-tests-library.py), and
/// what the app's root view installs for the screens it shows.
@MainActor
enum HostedApp {
    /// What the started app shows, which its delegate made as it launched.
    static var launchedSession: AppSessionHolder? {
        // The application's delegate is SwiftUI's, which passes on the
        // messages the app's own delegate answers.
        let selector = #selector(AppDelegate.sessionHolder)
        guard let delegate = UIApplication.shared.delegate as? NSObject,
            delegate.responds(to: selector)
        else {
            preconditionFailure("The app delegate must provide its launch session.")
        }
        guard let answer = delegate.perform(selector) else { return nil }
        guard let holder = answer.takeUnretainedValue() as? AppSessionHolder else {
            preconditionFailure("The app delegate returned an invalid launch session.")
        }
        return holder
    }

    private static var holder: AppSessionHolder {
        guard let holder = launchedSession else {
            preconditionFailure("The smoke tests require a fixture-backed app session.")
        }
        return holder
    }

    /// Whether the launch has opened its library.
    static func isLibraryOpen(_ holder: AppSessionHolder) -> Bool {
        if case .libraryOpen = holder.screen { return true }
        return false
    }

    /// Whether the library `libraryId` is the one the app shows open.
    private static func isOpen(_ libraryId: String) -> Bool {
        if case .libraryOpen(let service) = holder.screen {
            return service.libraryId == libraryId
        }
        return false
    }

    /// The open library, once the launch has opened it.
    static func library() async throws -> IosServices.AppService {
        let holder = holder
        try await Wait.until { isLibraryOpen(holder) }
        guard case .libraryOpen(let service) = holder.screen else {
            preconditionFailure("the library closed while a test began")
        }
        return service
    }

    /// Creates a library through the host's setup, as the welcome's form does
    /// (`LibrarySetup.createLibrary`), and opens it in place of the open one,
    /// as the app does with a library that setup produced. When `test` ends
    /// the library that was open opens again.
    static func openNewLibrary(for test: XCTestCase) async throws -> IosServices.AppService {
        let before = try await library()
        guard let ready = holder.ready else {
            preconditionFailure("a launch that opened its library brought the host up")
        }
        guard
            let original = try await ready.setup.listLibraries()
                .first(where: { $0.id == before.libraryId })
        else {
            preconditionFailure("the open library is one the host lists")
        }
        test.addTeardownBlock { @MainActor in
            holder.switchLibrary(original)
            try await Wait.until { isOpen(original.id) }
        }
        let created = try await ready.setup.createLibrary(
            "Smoke",
            ready.setup.setupSteps().setup
        )
        holder.openBootstrapped(created, warning: nil, notice: nil)
        let id = created.libraryId()
        try await Wait.until { isOpen(id) }
        return try await library()
    }

    /// `view` with what the app's root view installs over every screen.
    static func installed(_ view: some View) -> some View {
        guard let ready = holder.ready else {
            preconditionFailure("a launch that opened its library brought the host up")
        }
        return
            view
            .launchEnvironment(.init(ready: ready, bugReports: holder.bugReports))
            .environment(\.launchProblems, holder.launchProblems)
            .appAppearance()
    }
}

extension HostedApp {
    /// `view` with what the app's root view installs over every screen, over
    /// `host`, a fake host that needs no launched library.
    static func installed(_ view: some View, over host: FakeBridgeHost) -> some View {
        let reporter = RecordingBugReporter()
        let bugReports = BugReports(reporter)
        let wiring = host.wiring()
        let ready = ReadyLaunch(
            host: host,
            wiring: wiring,
            setup: LibrarySetup.live(
                host: host,
                deviceName: "iPhone",
                bugReporter: bugReports,
                wiring: wiring
            ),
            removals: LibraryRemovals.live(host: host, wiring: wiring)
        )
        return
            view
            .launchEnvironment(.init(ready: ready, bugReports: bugReports))
            .environment(\.launchProblems, .none)
            .appAppearance()
    }
}
