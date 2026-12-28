import BaeKit
import SwiftUI

extension Text {
    /// The count in the heading of a section of a person's page: how many
    /// albums, works or people the section lists, and how many of them the
    /// library holds (`held`) when the section also lists some it lacks.
    public static func sectionCount(_ count: Int, held: Int?) -> Text {
        guard let held, held < count else { return Text(count.formatted()) }
        return Text(
            "\(count), \(held) in your library",
            tableName: "Person",
            bundle: .baeKit
        )
    }
}
