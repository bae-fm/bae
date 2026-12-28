import BaeKit
import BaeKitStore

/// One save of the release editor as the app follows it: the bridge's save
/// that core tells whether it waits on a busy MusicBrainz, and the stop that
/// ends the wait. Shots and tests use a fixed source, which has no bridge
/// save.
public protocol ReleaseSaveSource: AnyObject, Sendable {
    /// The save that core writes the wait of; `nil` in shots and tests,
    /// which run without the bridge.
    var bridgeSave: BridgeReleaseSave? { get }

    /// Whether the save waits on a busy MusicBrainz, now and as it changes.
    func waitValues() -> PulledValues<Bool>

    /// Stop the save while it looks people up: it then writes nothing and
    /// fails as cancelled.
    func stop()
}

/// The bridge's save, and the call that reads its wait from the object that
/// made the save.
public final class BridgedReleaseSave: ReleaseSaveSource {
    private let save: BridgeReleaseSave
    private let unanswered: UnansweredCount?
    private let subscribe:
        @Sendable (BridgeReleaseSave) -> ReleaseSaveWaitSubscription

    public init(
        _ save: BridgeReleaseSave,
        unanswered: UnansweredCount?,
        subscribe:
            @escaping @Sendable (BridgeReleaseSave) ->
            ReleaseSaveWaitSubscription
    ) {
        self.save = save
        self.unanswered = unanswered
        self.subscribe = subscribe
    }

    public var bridgeSave: BridgeReleaseSave? { save }

    public func waitValues() -> PulledValues<Bool> {
        PulledValues(subscribe(save), unanswered: unanswered)
    }

    public func stop() {
        save.stop()
    }
}
