import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import SwiftUI

/// The Back of the Library's heading, which goes back to what `session` says
/// and is named for it. It reads the title of the place it goes back to
/// itself, so the Library's body doesn't redraw as that title changes.
public struct MacLibraryBack: View {
    @CountsBody(MacLibraryBack.self)
    private var countsBody

    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(UiStore.self)
    private var uiStore
    @Environment(Library.self)
    private var library
    @State
    private var reader = BackTitleReader()

    public init() {}

    public var body: some View {
        let mode = uiStore.libraryBrowserMode
        let target = session.backTarget(in: mode)
        let step = session.backStep(in: mode)
        Group {
            if let target, let step {
                MacBackButton(
                    backTitle: title(of: target),
                    onBack: { session.goBack(step) }
                )
            }
        }
        .readTask(id: target) {
            guard let target else {
                reader.close()
                return
            }
            reader.show(target, library: library) { [uiStore] in
                uiStore.showError($0)
            }
        }
        .onDisappear { reader.close() }
        .countsLayout(countsBody)
    }

    /// The name of `target`: the view's or the person's, known already, or the
    /// read's title once it has delivered.
    private func title(of target: LibraryBackTarget) -> String? {
        switch target {
        case .seeAll(let personName): personName
        case .view(let mode): mode.displayName
        case .album, .page: reader.title
        }
    }
}
