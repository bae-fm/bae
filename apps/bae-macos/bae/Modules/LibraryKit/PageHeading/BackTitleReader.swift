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
    private struct Title {
        let target: LibraryBackTarget
        let text: String
    }

    private var lastTitle: Title?

    func title(for target: LibraryBackTarget) -> String? {
        guard let lastTitle, lastTitle.target == target else { return nil }
        return lastTitle.text
    }

    @ObservationIgnored
    private var endRead: (() -> Void)?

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
                onValue: { [weak self] _, head in
                    self?.take(head?.name, for: target)
                },
                onError: { _, error in onError(error) }
            )
            reader.show(personId)
            endRead = { reader.close() }
        case .page(.work(let workId)):
            let reader = DetailReader<BridgeWorkSummary>(
                open: library.workPageReads.head,
                onValue: { [weak self] _, work in
                    self?.take(work?.title, for: target)
                },
                onError: { _, error in onError(error) }
            )
            reader.show(workId)
            endRead = { reader.close() }
        case .album(let albumId):
            let reader = DetailReader<BridgeAlbumHead>(
                open: library.albumPageReads.albumHead,
                onValue: { [weak self] _, head in
                    self?.take(head?.album.title, for: target)
                },
                onError: { _, error in onError(error) }
            )
            reader.show(albumId)
            endRead = { reader.close() }
        }
    }

    private func take(_ title: String?, for target: LibraryBackTarget) {
        lastTitle = title.map { Title(target: target, text: $0) }
    }

    /// End the read when its button goes away.
    func close() {
        endRead?()
        endRead = nil
    }
}
