import BaeKit
import BaeKitStore

/// One setup call as the app follows it: the bridge's setup, which the call
/// is handed, and its steps, for the view that draws them. Make one for each
/// call; the steps stop being read when it is released. Its stream is pulled
/// on `host`'s runtime.
public final class LibrarySetupSteps: Sendable {
    public let setup: BridgeLibrarySetup
    public let steps: LatestSource<SetupLine>
    private let feed: LatestFeed

    public convenience init(
        host: BridgeHost,
        bugReporter: any BridgeBugReporter
    ) {
        self.init(
            setup: BridgeLibrarySetup(host: host),
            bugReporter: bugReporter
        )
    }

    /// The steps of `setup`, which a test that has no host makes itself.
    public init(setup: BridgeLibrarySetup, bugReporter: any BridgeBugReporter) {
        self.setup = setup
        let stream = LatestStream<SetupLine>.setupLines()
        feed = stream.feed(from: setup, bugReporter: bugReporter)
        steps = stream.only
    }
}
