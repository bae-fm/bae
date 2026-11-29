import BaeKit
import SwiftUI

/// What a library's screens do to the session itself.
struct SessionActions {
    /// This iPhone's libraries, the open one first.
    let listLibraries: () async throws -> [BridgeLibrary]
    /// Open another of this iPhone's libraries in place of the open one.
    let switchLibrary: (BridgeLibrary) -> Void
}

extension EnvironmentValues {
    @Entry
    var sessionActions = SessionActions(
        listLibraries: {
            preconditionFailure("a library's screens run inside its session")
        },
        switchLibrary: { _ in
            preconditionFailure("a library's screens run inside its session")
        }
    )
}
