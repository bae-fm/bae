import BaeKit
import SwiftUI

/// Whose pictures a gallery shows, with the live read that returns them.
enum CoverGalleryOwner {
    case release(
        id: String,
        open: () -> KeyedDetailQuery<BridgeReleaseGallery, String>
    )
    case candidate(
        key: Data,
        open: () -> KeyedDetailQuery<BridgeCoverGallery, Data>
    )
}

/// Holds the gallery that core's live query returns for a library release or
/// a candidate, the picture the person focused, and the state of the lookup
/// of the catalogs' pictures. A lookup, or a change to the pictures the
/// gallery can show, writes the library, so the query delivers a new value.
@MainActor
@Observable
final class CoverGalleryState {
    /// The picture the person focused last. Until they focus one, this is nil
    /// and the gallery shows the owner's own cover.
    var focusedCover: BridgeCoverKey?
    private(set) var content = GalleryContent.empty
    private(set) var isRefreshing = true
    /// Why the last lookup of the catalogs' pictures failed.
    private(set) var failure: DisplayError?
    /// Why the live read failed.
    private(set) var readFailure: DisplayError?
    private let owner: CoverGalleryOwner
    private let refreshCovers: () async throws -> Void
    /// Ends the live read while the gallery is open.
    private var stopReading: (() -> Void)?
    private var refreshTask: Task<Void, Never>?

    init(
        owner: CoverGalleryOwner,
        refresh: @escaping () async throws -> Void
    ) {
        self.owner = owner
        refreshCovers = refresh
    }

    /// Follow the owner's gallery, then look the catalogs up again.
    func open() async {
        if stopReading == nil { follow() }
        await refresh()
    }

    func cancel() {
        refreshTask?.cancel()
        stopReading?()
        stopReading = nil
    }

    /// Look the catalogs up again, after a lookup failed.
    func retry() {
        refreshTask?.cancel()
        refreshTask = Task { await refresh() }
    }

    private func follow() {
        switch owner {
        case .release(let id, let open):
            let reader = KeyedDetailReader<BridgeReleaseGallery, String>(
                open: open,
                onValue: { [weak self] _, gallery in
                    self?.receive(gallery.map(GalleryContent.init))
                },
                onError: { [weak self] _, error in
                    self?.readFailure = DisplayError(error)
                }
            )
            reader.show(id)
            stopReading = { reader.close() }
        case .candidate(let key, let open):
            let reader = KeyedDetailReader<BridgeCoverGallery, Data>(
                open: open,
                onValue: { [weak self] _, gallery in
                    self?.receive(gallery.map(GalleryContent.init))
                },
                onError: { [weak self] _, error in
                    self?.readFailure = DisplayError(error)
                }
            )
            reader.show(key)
            stopReading = { reader.close() }
        }
    }

    private func receive(_ content: GalleryContent?) {
        self.content = content ?? .empty
        readFailure = nil
    }

    private func refresh() async {
        isRefreshing = true
        failure = nil
        do {
            try await refreshCovers()
            try Task.checkCancellation()
        }
        catch is CancellationError { return }
        catch {
            failure = DisplayError(error)?
                .rewording {
                    String(localized: "Failed to load covers: \($0)")
                }
        }
        isRefreshing = false
    }
}
