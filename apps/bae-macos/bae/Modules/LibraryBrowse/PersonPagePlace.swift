import BaeKit
import BaeKitViews
import SwiftUI

/// A place on a person's page, other than a row, that the page can keep where
/// it is while it is at the top of the screen.
enum PersonPagePlace: Hashable, Sendable {
    case header
    case bio
    /// What the page says about the catalogs' lists above its sections.
    case listsNotice
    /// Where the rows of a section start, under its heading.
    case sectionStart(BridgePersonSectionKind)

    /// A mark of no height that keeps this place.
    @MainActor
    var mark: some View {
        Color.clear
            .frame(height: 0)
            .id(self)
            .keptRow(id: self)
    }
}
