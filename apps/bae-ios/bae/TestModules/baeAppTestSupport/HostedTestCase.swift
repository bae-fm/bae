import HostForeground
import Synchronization
import UIKit
import XCTest

/// A case that opens a hosted window under the bundle's foreground session.
class HostedTestCase: XCTestCase {
    private let foreground = Mutex<HostForeground?>(nil)

    func installForeground(_ session: HostForeground?) {
        foreground.withLock { $0 = session }
    }

    @MainActor
    func reserveForeground() async throws {
        let session = try XCTUnwrap(
            foreground.withLock { $0 },
            "The iPhone test host did not register."
        )
        let turn = try await session.acquire()
        addTeardownBlock { try await turn.release() }
        if ProcessInfo.processInfo.isiOSAppOnMac,
            UIApplication.shared.applicationState != .active
        {
            _ = MacAppKit.application.perform(NSSelectorFromString("activate"))
            try await ActivationLoss.waitUntilActive()
        }
    }
}
