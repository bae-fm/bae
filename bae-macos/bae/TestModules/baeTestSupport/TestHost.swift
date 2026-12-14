import BaeKit
import BaeKitServices
import Foundation

/// The host a test hands the bridge a setup or an opening over: a fresh bae
/// directory in a temporary folder, with its keys and credentials in an
/// in-memory keychain, so no test reads or writes the login keychain. Each
/// test makes its own, and the folder goes when the host does.
enum TestHost {
    static func make() -> BridgeHost {
        do {
            return try BridgeHost.withTestKeyring(
                diagnostics: BaeDiagnostics.disabled(
                    bugReporter: RecordingBugReporter()
                ),
                appDir: BridgeAppDir.temporary()
            )
        }
        catch {
            preconditionFailure("The test host could not start: \(error)")
        }
    }
}

extension TestHost {
    /// `make` for another device of the started app's: every library it
    /// restores, joins or creates keeps its storage in the memory that
    /// `diagnostics`, the app's own, holds, so it reaches the storage of the
    /// library the run's fixture wrote.
    static func makeSharingMemoryStorage(
        _ diagnostics: BridgeDiagnostics
    ) -> BridgeHost {
        BaeHost.make {
            try BridgeHost.withMemoryStorage(
                diagnostics: diagnostics,
                appDir: BridgeAppDir.temporary()
            )
        }
    }
}

// The steps a test follows over its host, when it reads none of the bugs
// they report.

extension LibraryOpenProgress {
    convenience init(testHost: BridgeHost) {
        self.init(host: testHost, bugReporter: RecordingBugReporter())
    }
}

extension LibraryClosingSteps {
    convenience init(testHost: BridgeHost) {
        self.init(host: testHost, bugReporter: RecordingBugReporter())
    }
}

extension LibrarySetupSteps {
    convenience init(testHost: BridgeHost) {
        self.init(host: testHost, bugReporter: RecordingBugReporter())
    }
}
