import BaeKit
import SwiftUI

/// What a library's screens ask of the app around the session.
struct SessionActions {
    /// This iPhone's libraries, the open one first.
    let listLibraries: () async throws -> [BridgeLibrary]
    /// Open another of this iPhone's libraries in place of the open one.
    let switchLibrary: (BridgeLibrary) -> Void
    /// Close the open library for the welcome, which asks to remove it from
    /// this iPhone.
    let leaveLibrary: () -> Void
}

extension EnvironmentValues {
    @Entry
    var sessionActions = SessionActions(
        listLibraries: {
            preconditionFailure("a library's screens run inside its session")
        },
        switchLibrary: { _ in
            preconditionFailure("a library's screens run inside its session")
        },
        leaveLibrary: {
            preconditionFailure("a library's screens run inside its session")
        }
    )
}
