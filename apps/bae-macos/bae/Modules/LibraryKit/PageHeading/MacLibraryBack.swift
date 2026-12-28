import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import SwiftUI

/// The Back button for one heading destination. The button reads the
/// destination's title while the heading shows it.
struct MacLibraryBack: View {
    @CountsBody(MacLibraryBack.self)
    private var countsBody

    struct Destination: Hashable {
        let target: LibraryBackTarget
        let step: LibraryBackStep
    }

    let destination: Destination
    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(UiStore.self)
    private var uiStore
    @Environment(Library.self)
    private var library
    @Environment(AlbumDetailsReads.self)
    private var albumDetails
    @State
    private var reader = BackTitleReader()

    var body: some View {
        let target = destination.target
        Group {
            MacBackButton(
                backTitle: title(of: target),
                onBack: { session.goBack(destination.step) }
            )
        }
        .readTask(id: target) {
            guard !Task.isCancelled else { return }
            reader.show(
                target,
                library: library,
                albumDetails: albumDetails
            ) { [uiStore] in
                uiStore.showError($0)
            }
        }
        .onDisappear { reader.close() }
        .countsLayout(countsBody)
    }

    /// The name of `target`: the view's, known already, or the read's title
    /// once it has delivered.
    private func title(of target: LibraryBackTarget) -> String? {
        switch target {
        case .view(let mode): mode.displayName
        case .album, .page: reader.title(for: target)
        }
    }
}
