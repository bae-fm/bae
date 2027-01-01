import BaeKit
import BaeKitStore
import Foundation
import Observation
import os

private let logger = Logger.bae("LocalNetworkAccess")

/// Whether the system refuses bae the local network, as the process's host
/// hears it, for a screen that shows while no library is open: `follow` as the
/// screen appears and `stop` as it goes.
@MainActor
@Observable
public final class LocalNetworkAccess {
    public private(set) var refused = false
    @ObservationIgnored
    private let host: BridgeHost?
    /// Where the read counts.
    @ObservationIgnored
    private let unanswered: UnansweredCount?
    @ObservationIgnored
    private var following: ScreenSubscription<LocalNetworkRefusedSubscription>?

    public init(host: BridgeHost, unanswered: UnansweredCount?) {
        self.host = host
        self.unanswered = unanswered
    }

    #if DEBUG
        /// What the system says, for a screen drawn over no host.
        public init(refused: Bool) {
            self.refused = refused
            host = nil
            unanswered = nil
        }
    #endif

    func follow() {
        guard following == nil, let host else { return }
        following = ScreenSubscription(
            host.subscribeLocalNetworkRefused(),
            unanswered: unanswered,
            onValue: { [weak self] refused in
                guard let self, self.refused != refused else { return }
                self.refused = refused
            },
            onError: { error in
                logger.failure("the local network's access failed", error)
            }
        )
    }

    func stop() {
        following?.stop()
        following = nil
    }
}
