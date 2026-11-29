import SwiftUI

/// A screen the library pushes over its views.
enum LibraryRoute: Hashable {
    case album(id: String)
    case artist(id: String)
    case composer(id: String)
    case work(id: String)
    case libraries
    case history
}

extension EnvironmentValues {
    /// Push a screen over the library's views.
    @Entry
    var openLibraryRoute: (LibraryRoute) -> Void = { _ in
        preconditionFailure("a library's screens run inside its navigation")
    }
}
