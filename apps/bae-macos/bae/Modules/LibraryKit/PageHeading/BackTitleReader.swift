import BaeKit
import BaeKitServices
import LibraryKit
import SwiftUI

/// The live read of the title of the place the Library's Back goes to: the
/// person's name, the work's title or the album's title, which follows the
/// database while Back shows it. A target that is a view's name or a
/// person's whole list has its title already and reads nothing.
@MainActor
@Observable
final class BackTitleReader {
    /// The title the read last delivered, or `nil` before it has delivered.
    private(set) var title: String?

    @ObservationIgnored
    private var stop: (() -> Void)?

    /// Read the title of `target`, ending the read of the target before.
    func show(
        _ target: LibraryBackTarget,
        library: Library,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        close()
        switch target {
        case .seeAll, .view:
            break
        case .page(.person(let personId)):
            let reader = DetailReader<BridgePersonHead>(
                open: library.personReads.head,
                onValue: { [weak self] _, head in self?.title = head?.name },
                onError: { _, error in onError(error) }
            )
            reader.show(personId)
            stop = { reader.close() }
        case .page(.work(let workId)):
            let reader = DetailReader<BridgeWorkSummary>(
                open: library.workPageReads.head,
                onValue: { [weak self] _, work in
                    self?.title = work?.title
                },
                onError: { _, error in onError(error) }
            )
            reader.show(workId)
            stop = { reader.close() }
        case .album(let albumId):
            let reader = DetailReader<BridgeAlbumHead>(
                open: library.albumPageReads.albumHead,
                onValue: { [weak self] _, head in
                    self?.title = head?.album.title
                },
                onError: { _, error in onError(error) }
            )
            reader.show(albumId)
            stop = { reader.close() }
        }
    }

    /// End the read and forget its title.
    func close() {
        stop?()
        stop = nil
        title = nil
    }
}
