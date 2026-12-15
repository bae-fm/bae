import BaeKit
import BaeKitServices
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
    static var holder: AppSessionHolder {
        // The application's delegate is SwiftUI's, which passes on the
        // messages the app's own delegate answers.
        guard let delegate = UIApplication.shared.delegate as? NSObject,
            let answer = delegate.perform(#selector(AppDelegate.sessionHolder)),
            let holder = answer.takeUnretainedValue() as? AppSessionHolder
        else {
            preconditionFailure("the started bae's delegate gives its session holder")
        }
        return holder
    }

    /// Whether the launch has opened its library.
    static var isLibraryOpen: Bool {
        if case .libraryOpen = holder.screen { return true }
        return false
    }

    /// The open library, once the launch has opened it.
    static func library() async throws -> IosServices.AppService {
        try await Wait.until { isLibraryOpen }
        guard case .libraryOpen(let service) = holder.screen else {
            preconditionFailure("the library closed while a test began")
        }
        return service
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
