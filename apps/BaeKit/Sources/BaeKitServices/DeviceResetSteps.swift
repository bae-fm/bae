import BaeKit
import BaeKitStore
import Foundation
import Observation

extension BridgeError {
    /// Whether a reset that failed with this error offers Sign in again: the
    /// provider refused the sign-in the reset started from.
    public var offersSignIn: Bool {
        if case .Diagnostic(category: .signedOut, detail: _, fields: _) = self {
            true
        }
        else {
            false
        }
    }
}

extension BridgeCopyResetNotice {
    /// The notice's words: its first sentence, then one sentence for each
    /// kind of unsent work the reset did not keep.
    public var text: String {
        ([intro.localizedLine] + counts.map(\.localizedLine))
            .joined(separator: " ")
    }
}

/// One device reset as the app follows it: the setup the reset is handed,
/// where it stands, and the counted step it runs. Make one for each reset
/// and stop it once the reset ends. Its states and steps are pulled on
/// `host`'s runtime.
@MainActor
@Observable
public final class DeviceResetSteps {
    /// Where the reset stands and whether it can still be cancelled, which it
    /// can while it signs in; nil until it says.
    public var state: BridgeBootstrapState? { following.state }
    /// The counted step the reset runs, for the line that draws it.
    public var steps: LatestSource<BridgeBootstrapStep> { following.steps }
    public var setup: BridgeLibrarySetup { following.setup }
    /// What a call that signs in is handed, which `cancel` sends.
    public let cancellation: BridgeCancellation
    private let following: BootstrapFollowing

    public convenience init(
        host: BridgeHost,
        bugReporter: BugReports
    ) {
        self.init(
            setup: BridgeLibrarySetup(host: host),
            bugReporter: bugReporter,
            cancellation: BridgeCancellation()
        )
    }

    /// The steps of `setup`, which a test that has no host makes itself.
    public convenience init(
        setup: BridgeLibrarySetup,
        bugReporter: BugReports,
        cancellation: BridgeCancellation
    ) {
        self.init(
            following: BootstrapFollowing(
                setup: setup,
                bugReporter: bugReporter
            ),
            cancellation: cancellation
        )
    }

    /// The steps of the reset that `following` follows.
    init(following: BootstrapFollowing, cancellation: BridgeCancellation) {
        self.following = following
        self.cancellation = cancellation
    }

    /// Give up the reset's sign-in. A reset under way goes on.
    public func cancel() {
        cancellation.cancel()
    }

    /// Stop following; the status stays as it last was.
    public func stop() {
        following.stop()
    }
}
