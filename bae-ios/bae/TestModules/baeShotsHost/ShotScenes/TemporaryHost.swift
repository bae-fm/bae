import BaeKit
import BaeKitServices

/// A host over a fresh bae directory in a temporary folder, whose keys stay
/// in an in-memory keychain, for the opens, closes and resets a scene shows: it
/// reads no library and never the simulator's keychain.
enum TemporaryHost {
    static let shared: BridgeHost = BaeHost.withTestKeyring(
        diagnostics: BaeDiagnostics.disabled(bugReporter: CoreBugReporter()),
        appDir: {
            do {
                return try BridgeAppDir.temporary()
            }
            catch {
                preconditionFailure("a temporary bae directory could not be made: \(error)")
            }
        }()
    )
}
