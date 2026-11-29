import BaeKit
import SwiftUI

/// An artist's page: the artist's row, the other names their tracks credit
/// them by, and their albums, each opening its page. Its More menu edits the
/// artist and merges it with another; after a merge the page shows the
/// artist both became.
struct ArtistPageContainer: View {
    let artistId: String
    let back: Text

    @Environment(Library.self)
    private var library

    var body: some View {
        DetailReadContainer(id: artistId, open: library.artistDetail) { state, retry in
            ArtistPage(state: state, retry: retry, back: back)
        }
    }
}

/// What the artist page opens over itself: nothing, or one step of an edit
/// or a merge.
enum ArtistTask: Equatable {
    case none
    /// The Edit artist sheet.
    case editing
    /// The sheet that finds the other artist of a merge.
    case pickingMerge
    /// The alert that asks which name the merge with `other` keeps.
    case confirmingMerge(other: BridgeArtistSummary)
}

/// The artist page as its read answered, with what its More menu opens.
private struct ArtistPage: View {
    let state: DetailReadState<BridgeArtistDetail>
    let retry: () -> Void
    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var task = ArtistTask.none
    /// What the merge sheet's field holds.
    @State
    private var mergeText = ""

    var body: some View {
        IosDetailScreen(back: back) {
            if case .read = state {
                IosMoreMenu {
                    Button("Edit artist…") { task = .editing }
                    Button("Merge artist…") {
                        mergeText = ""
                        task = .pickingMerge
                    }
                }
            }
        } content: {
            switch state {
            case .reading, .missing:
                EmptyView()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load this artist"),
                    error: error,
                    retry: retry
                )
            case .read(let detail):
                page(detail)
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        .sheet(isPresented: isShown(.editing)) {
            if case .read(let detail) = state {
                ArtistEditSheet(artist: detail.artist)
            }
        }
        .sheet(isPresented: isShown(.pickingMerge)) {
            if case .read(let detail) = state {
                ArtistMergeSheet(artist: detail.artist, text: $mergeText) { other in
                    task = .confirmingMerge(other: other)
                }
            }
        }
        .overlay {
            if case .read(let detail) = state, case .confirmingMerge(let other) = task {
                ArtistMergeAlert(
                    artist: detail.artist,
                    other: other,
                    isPresented: isShown(task),
                    onMerge: { merge(detail.artist, with: other, keeping: $0) }
                )
            }
        }
    }

    /// Whether `shown` is the page's task, and closing it ends the task.
    private func isShown(_ shown: ArtistTask) -> Binding<Bool> {
        Binding(
            get: { task == shown },
            set: { if !$0, task == shown { task = .none } }
        )
    }

    private func merge(
        _ artist: BridgeArtistSummary,
        with other: BridgeArtistSummary,
        keeping kept: BridgeKeptName
    ) {
        let merge = library.artistWrites.merge
        let (artistId, otherId) = (artist.artistId, other.artistId)
        messages.perform("merge artist \(artistId) with \(otherId)") {
            _ = try await merge(artistId, otherId, kept)
        }
    }

    private func page(_ detail: BridgeArtistDetail) -> some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            IosLibraryRow(
                title: detail.artist.name,
                subtitle: detail.artist.countLine.localizedLine,
                art: .picture(detail.artist.image.map(ImageContent.libraryImage)),
                first: true,
                action: nil
            )
            if !detail.creditNames.isEmpty {
                IosArtistOtherNames(detail.creditNames.map(\.credit.name))
            }
            IosListHeading(Text("Albums"))
            ForEach(Array(detail.albums.enumerated()), id: \.element.album.id) { index, row in
                IosLibraryRow(
                    title: row.album.title,
                    subtitle: row.album.year.map { PressingText.year($0) },
                    art: .cover(row.album.cover.map(ImageContent.libraryImage)),
                    first: index == 0
                ) {
                    open(.album(id: row.album.id))
                }
            }
        }
    }
}
