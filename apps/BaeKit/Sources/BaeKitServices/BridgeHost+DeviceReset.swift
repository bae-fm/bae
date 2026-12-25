import BaeKit
import BaeKitStore
import Foundation
import Observation

extension BridgeHost {
    /// Load a closed library from storage again under a fresh device id,
    /// returning its open store and the error a partly finished reset
    /// reported. The caller closed the library and showed the reset's warning
    /// before calling; nothing is shown after. The reset writes each step of
    /// loading the library into `setup`'s stream as it runs.
    public func resetDevice(
        libraryId: String,
        deviceName: String,
        setup: BridgeLibrarySetup
    ) async throws -> (library: OpenedLibrary, warning: BridgeError?) {
        let reset = try prepareDeviceReset(
            libraryId: libraryId,
            deviceName: deviceName
        )
        return Self.reset(try await reset.confirm(setup: setup))
    }

    /// Reset as `resetDevice` does, once the provider refused the sign-in core
    /// kept: sign in again to the provider of the library's location, then
    /// reset through that sign-in. Cancelling `steps` stops a sign-in that
    /// still waits.
    @MainActor
    public func resetDeviceSignedIn(
        libraryId: String,
        deviceName: String,
        steps: DeviceResetSteps
    ) async throws -> (library: OpenedLibrary, warning: BridgeError?) {
        let reset = try prepareDeviceReset(
            libraryId: libraryId,
            deviceName: deviceName
        )
        return Self.reset(
            try await reset.confirmSignedIn(
                setup: steps.setup,
                cancellation: steps.cancellation
            )
        )
    }

    /// Finish a reset of a library's copy on this device that stopped
    /// partway, from what core kept: the device name it began with, and no
    /// warning, which the person accepted when it began. A cancel can't stop
    /// a reset under way, so none is offered. Returns as `resetDevice` does.
    public func finishReset(
        libraryId: String,
        setup: BridgeLibrarySetup
    ) async throws -> (library: OpenedLibrary, warning: BridgeError?) {
        Self.reset(
            try await resumeReplacement(
                libraryId: libraryId,
                by: .reset,
                setup: setup,
                cancellation: BridgeCancellation()
            )
        )
    }

    /// Finish a reset that stopped partway after the provider refused the
    /// sign-in core kept for it: sign in again to the provider of the
    /// library's location, then finish the reset through that sign-in.
    /// Cancelling `steps` stops a sign-in that still waits. Returns as
    /// `resetDevice` does.
    @MainActor
    public func finishResetSignedIn(
        libraryId: String,
        steps: DeviceResetSteps
    ) async throws -> (library: OpenedLibrary, warning: BridgeError?) {
        Self.reset(
            try await finishResetSignedIn(
                libraryId: libraryId,
                setup: steps.setup,
                cancellation: steps.cancellation
            )
        )
    }

    /// A reset's open store, and the error a partly finished reset reported.
    private static func reset(_ result: BridgeBootstrapResult) -> (
        library: OpenedLibrary, warning: BridgeError?
    ) {
        switch result {
        case .opened(let library):
            return (library, nil)
        case .published(let library, let warning):
            return (library, warning)
        case .savedCodeRemoved, .declined, .joinRequestSent, .callUnderWay:
            preconditionFailure(
                "a device reset reads no code and runs on a library this device lists"
            )
        }
    }
}

extension BridgeError {
    /// Whether a reset that failed with this error offers Sign in again: the
    /// provider refused the sign-in the reset started from.
    public var offersSignIn: Bool {
        if case .Diagnostic(category: .signedOut, detail: _) = self {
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
        ([localizedCoreString(introKey)] + counts.map(\.localizedLine))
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
    /// Where the reset stands; nil until it says.
    public var status: BridgeBootstrapStatus? { following.state?.status }
    /// Whether the reset can still be cancelled: while it signs in.
    public var cancellable: Bool { following.state?.cancellable == true }
    /// The counted step the reset runs, for the line that draws it.
    public var steps: LatestSource<BridgeBootstrapStep> { following.steps }
    public var setup: BridgeLibrarySetup { following.setup }
    /// What a call that signs in is handed, which `cancel` sends.
    public let cancellation: BridgeCancellation
    private let following: BootstrapFollowing

    public convenience init(
        host: BridgeHost,
        bugReporter: any BridgeBugReporter
    ) {
        self.init(
            setup: BridgeLibrarySetup(host: host),
            bugReporter: bugReporter,
            cancellation: BridgeCancellation()
        )
    }

    /// The steps of `setup`, which a test that has no host makes itself.
    public init(
        setup: BridgeLibrarySetup,
        bugReporter: any BridgeBugReporter,
        cancellation: BridgeCancellation
    ) {
        self.cancellation = cancellation
        following = BootstrapFollowing(
            setup: setup,
            bugReporter: bugReporter
        )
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
