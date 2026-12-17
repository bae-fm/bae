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
struct HostedApp {
    private let holder: AppSessionHolder
    private let ready: ReadyLaunch

    init() throws {
        // SwiftUI's delegate forwards this selector to the app's delegate.
        let selector = #selector(AppDelegate.sessionHolder)
        let delegate = try XCTUnwrap(UIApplication.shared.delegate as? NSObject)
        let session =
            delegate.responds(to: selector)
            ? delegate.perform(selector)?.takeUnretainedValue() as? AppSessionHolder : nil
        holder = try XCTUnwrap(session, "The smoke tests need a launch with a fixture library.")
        ready = try XCTUnwrap(holder.ready, "The app could not start the library host.")
    }

    func library(id: String? = nil) async throws -> IosServices.AppService {
        try await Wait.until {
            guard let service = holder.displayedLibrary else { return false }
            return id == nil || service.libraryId == id
        }
        return try XCTUnwrap(holder.displayedLibrary)
    }

    /// Creates a library through the host's setup, as the welcome's form does
    /// (`LibrarySetup.createLibrary`), and opens it in place of the open one,
    /// as the app does with a library that setup produced. When `test` ends
    /// the library that was open opens again.
    func openNewLibrary(for test: XCTestCase) async throws -> IosServices.AppService {
        let before = try await library()
        let libraries = try await ready.setup.listLibraries()
        let original = try XCTUnwrap(libraries.first { $0.id == before.libraryId })
        test.addTeardownBlock { @MainActor in
            self.holder.switchLibrary(original)
            _ = try await self.library(id: original.id)
        }
        let created = try await ready.setup.createLibrary(
            "Smoke",
            ready.setup.setupSteps().setup
        )
        holder.openBootstrapped(created, warning: nil, notice: nil)
        return try await library(id: created.libraryId())
    }

    /// `view` with what the app's root view installs over every screen.
    func installed(_ view: some View) -> some View {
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
