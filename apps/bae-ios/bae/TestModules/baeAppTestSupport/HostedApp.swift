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

/// The started bae, which a run of the smoke tests is hosted in: the library its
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
        var found: IosServices.AppService?
        try await Wait.until {
            if case .failed = holder.screen { return true }
            guard let service = holder.displayedLibrary,
                id == nil || service.libraryId == id
            else { return false }
            found = service
            return true
        }
        return try XCTUnwrap(found, "The app failed to open the test library.")
    }

    /// The iPhone welcome offers codes. Use the host to create an empty
    /// library, then open it as the app opens a library from a code.
    func openNewLibrary(for test: XCTestCase) async throws -> IosServices.AppService {
        let originalID = try await library().libraryId
        let created = try await ready.setup.createLibrary(
            "Smoke",
            ready.setup.setupSteps().setup
        )
        let createdID = created.libraryId()
        test.addTeardownBlock { @MainActor in
            self.holder.openLibrary(originalID)
            _ = try await self.library(id: originalID)
            let libraries = try await self.ready.setup.listLibraries()
            let temporary = try XCTUnwrap(libraries.first { $0.id == createdID })
            let removals = self.ready.removals
            let loss = await removals.loss(closedLibrary: temporary)
            await removals.remove(closedLibrary: temporary, losing: try XCTUnwrap(loss)).value
            XCTAssertNil(removals.failed)
            XCTAssertNil(removals.unfinishedError)
        }
        holder.openBootstrapped(created, warning: nil, notice: nil)
        return try await library(id: createdID)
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
                wiring: wiring,
                decodeCode: { [codes = host.codes] code in
                    try codes.value[code] ?? decodeCodeInfo(code: code)
                },
                makeBootstrap: {
                    host.bootstrap(deviceName: "iPhone", bugReporter: bugReports)
                }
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
