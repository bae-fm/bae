import HostForeground
import Synchronization
import XCTest

/// A case that opens a hosted window under the bundle's foreground session.
class HostedTestCase: XCTestCase {
    private let foreground = Mutex<HostForeground?>(nil)

    func installForeground(_ session: HostForeground?) {
        foreground.withLock { $0 = session }
    }

    /// The bundle's foreground session, from which a menu the case opens on a
    /// Mac takes its turn (`MacAppKit`).
    func foregroundSession() throws -> HostForeground {
        try XCTUnwrap(
            foreground.withLock { $0 },
            "The iPhone test host did not register."
        )
    }
}
