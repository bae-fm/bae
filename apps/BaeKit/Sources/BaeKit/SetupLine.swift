import BaeBridge

/// What a setup call is doing now: a step of its own, or a step coven runs
/// as the call sets the library's storage up.
public enum SetupLine: Sendable, Equatable {
    case step(BridgeSetupProgress)
    case storage(BridgeStorageSetupProgress)
}
