import BaeKit
import SwiftUI

/// The words of the pages of an album and of a work that the library lacks.
extension Text {
    /// What the page of an album or a work says while the library lacks it.
    public static var notInLibrary: Text {
        Text("Not in your library", tableName: "Person", bundle: .baeKit)
    }

    public static var fetchingTracksAndCredits: Text {
        Text(
            "Fetching tracks and credits…",
            tableName: "Person",
            bundle: .baeKit
        )
    }

    public static var fetchingCreditsAndParts: Text {
        Text(
            "Fetching credits and parts…",
            tableName: "Person",
            bundle: .baeKit
        )
    }
}
