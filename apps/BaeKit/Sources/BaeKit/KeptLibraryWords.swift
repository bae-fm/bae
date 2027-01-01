import Foundation

/// What the Mac and the iPhone say alike of a library that one of the
/// person's computers keeps. Each function takes that computer's name.
public enum KeptLibraryWords {
    /// The heading of how this device is connected to `computer`.
    public static func keptOn(_ computer: String) -> String {
        String(
            localized: "Kept on \(computer)",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }

    /// The title of the row that says how this device is connected.
    public static var connection: String {
        String(
            localized: "Connection",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }

    /// Where a release is that `computer` has.
    public static func on(_ computer: String) -> String {
        String(
            localized: "On \(computer)",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }

    /// The title of the notice under a code for a new device, while
    /// `computer` does not answer.
    public static func noAnswer(_ computer: String) -> String {
        String(
            localized: "\(computer) does not answer",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }

    /// What that notice says of the code.
    public static var newDeviceWaits: String {
        String(
            localized: "The new device cannot connect until it does.",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }

    /// What the question before a library is removed from this device says.
    public static func remains(on computer: String) -> String {
        String(
            localized:
                "The library will remain on \(computer) and on your other devices.",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }

    /// Why an admin cannot remove `person`, whose `computer` keeps the library.
    public static func cannotRemove(_ person: String, computer: String)
        -> String
    {
        String(
            localized:
                "\(computer) keeps this library, so you cannot remove \(person).",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }

    /// What the restore code is for. A library that a computer keeps is lost
    /// with that computer, and no code brings it back.
    public static func restoreCodeUse(_ computer: String) -> String {
        String(
            localized:
                "Print this code or save it in a password manager. It adds a new device while \(computer) keeps this library. It cannot bring the library back if you lose \(computer).",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }

    /// What deleting an album deletes and keeps. Any of the person's computers
    /// may have imported the files.
    public static var albumDeletion: String {
        String(
            localized:
                "bae will permanently delete every release of this album from your devices, and keep the original files in the folders they were imported from.",
            table: "KeptLibrary",
            bundle: .baeKit
        )
    }
}
