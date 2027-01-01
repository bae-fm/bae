import BaeKit
import SwiftUI

/// Gives the screens under it where the library is kept, as its recorded
/// storage says. It reads the storage in its own body, so a change of it runs
/// the views that name the library's home and not the ones around them.
private struct LibraryHomeReader: ViewModifier {
    let configStore: ConfigStore

    func body(content: Content) -> some View {
        content.environment(\.libraryHome, configStore.home)
    }
}

extension View {
    /// Name the home of the library of `configStore` in the screens under this
    /// view.
    public func libraryHome(of configStore: ConfigStore) -> some View {
        modifier(LibraryHomeReader(configStore: configStore))
    }
}
