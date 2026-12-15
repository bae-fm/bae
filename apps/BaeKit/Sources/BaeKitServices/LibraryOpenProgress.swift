import BaeKit
import BaeKitStore

/// One open of a library as the app follows it: the bridge's opening, which
/// the call that opens the library is handed, and its steps, for the view
/// that draws them. Make one for each call; the steps stop being read when
/// it is released. Its stream is pulled on `host`'s runtime.
public final class LibraryOpenProgress: Sendable {
    public let opening: BridgeLibraryOpening
    public let steps: LatestSource<BridgeOpenProgress>
    private let feed: LatestFeed

    public convenience init(
        host: BridgeHost,
        bugReporter: any BridgeBugReporter
    ) {
        self.init(
            opening: BridgeLibraryOpening(host: host),
            bugReporter: bugReporter
        )
    }

    /// The progress of `opening`, which a test that has no host makes itself.
    public init(
        opening: BridgeLibraryOpening,
        bugReporter: any BridgeBugReporter
    ) {
        self.opening = opening
        let stream = LatestStream<BridgeOpenProgress>.openProgress()
        feed = stream.feed(from: opening, bugReporter: bugReporter)
        steps = stream.only
    }
}
