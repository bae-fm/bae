import BaeKit
import BaeKitServices
import LibraryKit
import SwiftUI

/// The live read of the title of the place the Library's Back goes to: the
/// person's name, the work's title or the album's title, which follows the
/// database while Back shows it. The album is one the library holds or one it
/// lacks. A target that is a view's name has its title
/// already and reads nothing.
@MainActor
@Observable
final class BackTitleReader {
    private struct Title {
        let target: LibraryBackTarget
        let text: String
    }

    /// Forgetting a title notifies no view: a view reads only the title of
    /// its own target, and forgets it by changing target or going away.
    @ObservationIgnored
    private var lastTitle: Title?

    func title(for target: LibraryBackTarget) -> String? {
        access(keyPath: \.lastTitle)
        guard let lastTitle, lastTitle.target == target else { return nil }
        return lastTitle.text
    }

    @ObservationIgnored
    private var endRead: (() -> Void)?

    /// Read the title of `target`, ending the read of the target before.
    func show(
        _ target: LibraryBackTarget,
        library: Library,
        albumDetails: AlbumDetailsReads,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        stopReading()
        if let lastTitle, lastTitle.target != target { self.lastTitle = nil }
        switch target {
        case .view:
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
        case .page(.lackedAlbum(let itemId)):
            let reader = DetailReader<BridgeLackedAlbum>(
                open: albumDetails.lackedAlbum,
                onValue: { [weak self] _, album in
                    self?.take(album?.title, for: target)
                },
                onError: { _, error in onError(error) }
            )
            reader.show(itemId)
            endRead = { reader.close() }
        case .page(.lackedWork(let workKey)):
            let reader = DetailReader<BridgeLackedWork>(
                open: library.workPageReads.lackedWork,
                onValue: { [weak self] _, work in
                    self?.take(work?.title, for: target)
                },
                onError: { _, error in onError(error) }
            )
            reader.show(workKey)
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
        withMutation(keyPath: \.lastTitle) {
            lastTitle = title.map { Title(target: target, text: $0) }
        }
    }

    /// End the read when its button goes away, and forget its title, which
    /// no longer follows the database.
    func close() {
        stopReading()
        lastTitle = nil
    }

    private func stopReading() {
        endRead?()
        endRead = nil
    }
}
