import BaeKit
import BaeKitStore
import FakeCore
import Foundation

@testable import MacServices

/// A save of the editor's form that waits on a busy MusicBrainz, for shots
/// and tests, which run without the bridge.
final class FixedReleaseSave: ReleaseSaveSource {
    var bridgeSave: BridgeReleaseSave? { nil }

    func waitValues() -> PulledValues<Bool> {
        PulledValues(FixedSubscription(value: true), unanswered: nil)
    }

    func stop() {}
}
