import Foundation

/// The words of the pages of what the library lacks that a view takes as text.
extension String {
    public static var notInLibrary: String {
        String(
            localized: "Not in your library",
            table: "Person",
            bundle: .baeKit
        )
    }

    /// The link to an album or work that the library gained while its page
    /// showed it as lacked.
    public static var viewInLibrary: String {
        String(localized: "View in library", table: "Person", bundle: .baeKit)
    }
}
