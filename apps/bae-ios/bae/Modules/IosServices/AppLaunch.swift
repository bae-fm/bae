import BaeKit
import BaeKitServices

/// What launch brought up: the process-lifetime host and what launch found
/// wrong that no library changes, or why bae could not start.
public enum AppLaunch {
    case ready(BridgeHost, LaunchProblems)
    /// Building bae's directory or the host failed, at the step the failure
    /// names: opening the keychain, or another start-up step.
    case failed(ScreenFailure)
}

/// What a launch that brought the host up gives the screens: the host,
/// what the welcome lists and starts (the libraries, saved restore codes,
/// restores and joins), and removing libraries from where the welcome and
/// the Libraries screen list them.
@MainActor
public struct ReadyLaunch {
    public let host: BridgeHost
    public let wiring: HostWiring
    public let setup: LibrarySetup
    public let removals: LibraryRemovals

    public init(
        host: BridgeHost,
        wiring: HostWiring,
        setup: LibrarySetup,
        removals: LibraryRemovals
    ) {
        self.host = host
        self.wiring = wiring
        self.setup = setup
        self.removals = removals
    }
}
