import BaeKit
import SwiftUI

/// What a library's screens ask of the app around the session.
public struct SessionActions {
    /// This iPhone's libraries, the open one first.
    public let listLibraries: () async throws -> BridgeLibraryListing
    /// Open another of this iPhone's libraries in place of the open one.
    public let switchLibrary: (BridgeLibrary) -> Void
    /// The reset of the open library, whose warning the caller shows before
    /// it confirms the reset with `resetDevice`.
    public let prepareDeviceReset: () throws -> BridgeDeviceReset
    /// Reset the open library's copy from where the library is stored, once
    /// the person accepted the reset's warning.
    public let resetDevice: (BridgeDeviceReset, BridgeStoredAt) -> Void
    /// Close the open library and ask for the person's restore code to
    /// restore it over this iPhone's copy. Takes what the restore does to the
    /// copy, which the screen says first.
    public let restoreFromCode: (BridgeMessage) -> Void
    /// Close the open library for the welcome, which asks to remove it from
    /// this iPhone.
    public let leaveLibrary: () -> Void
    /// Sign in again to the open library's Dropbox or OneDrive, with the
    /// setup that shows its steps; nil in an edition with no providers.
    public let signInAgain: ((BridgeStorageSetupRun) async throws -> BridgeStorageSetup)?

    public init(
        listLibraries: @escaping () async throws -> BridgeLibraryListing,
        switchLibrary: @escaping (BridgeLibrary) -> Void,
        prepareDeviceReset: @escaping () throws -> BridgeDeviceReset,
        resetDevice: @escaping (BridgeDeviceReset, BridgeStoredAt) -> Void,
        restoreFromCode: @escaping (BridgeMessage) -> Void,
        leaveLibrary: @escaping () -> Void,
        signInAgain: ((BridgeStorageSetupRun) async throws -> BridgeStorageSetup)?
    ) {
        self.listLibraries = listLibraries
        self.switchLibrary = switchLibrary
        self.prepareDeviceReset = prepareDeviceReset
        self.resetDevice = resetDevice
        self.restoreFromCode = restoreFromCode
        self.leaveLibrary = leaveLibrary
        self.signInAgain = signInAgain
    }
}

extension EnvironmentValues {
    @Entry
    public var sessionActions = SessionActions(
        listLibraries: {
            preconditionFailure("a library's screens run inside its session")
        },
        switchLibrary: { _ in
            preconditionFailure("a library's screens run inside its session")
        },
        prepareDeviceReset: {
            preconditionFailure("a library's screens run inside its session")
        },
        resetDevice: { _, _ in
            preconditionFailure("a library's screens run inside its session")
        },
        restoreFromCode: { _ in
            preconditionFailure("a library's screens run inside its session")
        },
        leaveLibrary: {
            preconditionFailure("a library's screens run inside its session")
        },
        signInAgain: nil
    )
}
