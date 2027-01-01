import BaeKit
import BaeKitServices
import Foundation

public enum LibraryRemovalConfirmation {
    /// What ends a library on this Mac: a synced library is removed. One that
    /// never synced, which exists only here, is deleted, and so is one that this
    /// Mac keeps, whose other devices sync with the copy here.
    public enum Ending {
        case remove
        case delete

        public init(syncs: Bool) {
            self = syncs ? .remove : .delete
        }

        /// A library that can't open is removed, unless this Mac keeps it:
        /// whether it has a cloud copy can't be read.
        public init(of library: BridgeLibrary) {
            if library.keptHere {
                self = .delete
            }
            else if case .openable(let storage) = library.state {
                self.init(syncs: storage != nil)
            }
            else {
                self = .remove
            }
        }

        /// The button that ends the library, in a row and in the
        /// confirmation.
        public var action: String {
            switch self {
            case .remove: String(localized: "Remove")
            case .delete: String(localized: "Delete")
            }
        }

        /// The menu item that asks to end the library.
        public var menuItem: String {
            switch self {
            case .remove: String(localized: "Remove…")
            case .delete: String(localized: "Delete…")
            }
        }
    }

    /// A synced library stays in storage and on the person's other devices. A
    /// never-synced library has no other copy: it is deleted for good, while
    /// indexed audio files stay in the user's folders.
    public static func message(syncs: Bool) -> String {
        guard syncs else {
            return String(
                localized:
                    "This library is not synced, so it will be deleted for good. Your audio files stay in their folders."
            )
        }
        return String(
            localized:
                "The library will remain in the cloud and on your other devices."
        )
    }

    /// The Mac that keeps the library deletes the copy that the other devices
    /// sync with, and the restore code, which could restore nothing any more.
    private static var keptHereMessage: String {
        String(
            localized:
                "Sync will end for your other devices, which keep what they have. Your audio files stay in their folders. bae will delete the files other computers sent to this Mac, and this library’s restore code from iCloud Keychain."
        )
    }

    /// The confirmation's question, naming the library.
    public static func title(for library: BridgeLibrary) -> String {
        switch Ending(of: library) {
        case .remove:
            String(localized: "Remove \(library.title) from this Mac?")
        case .delete: String(localized: "Delete \(library.title)?")
        }
    }

    /// Whether the confirmation leads with a warning that changes this Mac
    /// hasn't sent will be lost: only when the bridge found some. A library
    /// that couldn't be counted says so in its message instead, and one that
    /// this Mac keeps is deleted whole.
    public static func warnsOfUnsent(
        _ loss: RemovalLoss,
        removing library: BridgeLibrary
    ) -> Bool {
        switch loss {
        case .counted(let holdsUnsent, _): holdsUnsent && !library.keptHere
        case .uncounted: false
        }
    }

    /// The confirmation's text under its title, for removing `library`, which
    /// isn't open, losing `loss`. A library that can't open is deleted from
    /// this Mac without leaving, so storage plays no part, and whether it has
    /// a cloud copy can't be read. While the computer that keeps the library
    /// does not answer, this Mac leaves without telling it.
    public static func message(
        for library: BridgeLibrary,
        losing loss: RemovalLoss
    )
        -> String
    {
        if library.keptHere { return keptHereMessage }
        switch loss {
        case .counted(_, let computer?):
            return String(
                localized:
                    "\(computer) does not answer. bae will remove the library from this Mac, which stays in the library’s list of devices."
            )
        case .counted(_, nil):
            guard case .openable(let storage) = library.state else {
                preconditionFailure(
                    "only a library that opens has its unsent changes counted"
                )
            }
            if case .ownComputer(let computer?) = storage {
                return String(
                    localized:
                        "The library will remain on \(computer) and on your other devices."
                )
            }
            return message(syncs: storage != nil)
        case .uncounted:
            return String(
                localized:
                    "This library cannot be opened, so any changes on this Mac that were not sent are lost. Its copy on this Mac is deleted; if the library is kept in the cloud, it stays there."
            )
        }
    }
}
