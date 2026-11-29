import BaeKit
import SwiftUI

/// What a library's screens ask of the app around the session.
struct SessionActions {
    /// This iPhone's libraries, the open one first.
    let listLibraries: () async throws -> [BridgeLibrary]
    /// Open another of this iPhone's libraries in place of the open one.
    let switchLibrary: (BridgeLibrary) -> Void
    /// The reset of the open library, whose warning the caller shows before
    /// it confirms the reset with `resetDevice`.
    let prepareDeviceReset: () throws -> BridgeDeviceReset
    /// Reset from cloud for the open library, once the person accepted the
    /// reset's warning.
    let resetDevice: (BridgeDeviceReset) -> Void
    /// Close the open library and ask for the person's restore code to
    /// restore it over this iPhone's copy.
    let restoreFromCode: () -> Void
    /// Close the open library for the welcome, which asks to remove it from
    /// this iPhone.
    let leaveLibrary: () -> Void
    /// Sign in again to the open library's Dropbox or OneDrive, with the
    /// setup that shows its steps; nil in an edition with no providers.
    let signInAgain: ((BridgeLibrarySetup) async throws -> BridgeStorageSetup)?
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
        prepareDeviceReset: {
            preconditionFailure("a library's screens run inside its session")
        },
        resetDevice: { _ in
            preconditionFailure("a library's screens run inside its session")
        },
        restoreFromCode: {
            preconditionFailure("a library's screens run inside its session")
        },
        leaveLibrary: {
            preconditionFailure("a library's screens run inside its session")
        },
        signInAgain: nil
    )
}
