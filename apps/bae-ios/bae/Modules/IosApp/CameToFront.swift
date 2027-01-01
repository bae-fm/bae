import BaeKit
import UIKit

/// Tells core each time the app becomes active, which makes core look at once
/// for the computer that keeps the library and ask again whether iOS refuses
/// bae the local network. iOS says that the app became active at launch, on a
/// return from the background or from Settings, and after a system alert
/// closes. It observes for as long as it lives.
@MainActor
final class CameToFront: NSObject {
    private let host: BridgeHost

    init(host: BridgeHost, notifications: NotificationCenter) {
        self.host = host
        super.init()
        notifications.addObserver(
            self,
            selector: #selector(becameActive),
            name: UIApplication.didBecomeActiveNotification,
            object: nil
        )
    }

    @objc
    private func becameActive() {
        host.cameToFront()
    }
}
