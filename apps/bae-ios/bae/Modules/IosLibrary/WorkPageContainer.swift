import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A work's page: the work's row, its parts, the releases that perform it
/// and the recordings of it, each opening its page.
public struct WorkPageContainer: View, Equatable {
    @CountsBody(WorkPageContainer.self)
    private var countsBody

    let workId: String
    let back: Text

    @Environment(Library.self)
    private var library
    /// The page's five reads, which show the work in place.
    @State
    private var reading = WorkPageReading()
    @Environment(\.openLibraryRoute)
    private var open
    /// How far the page has scrolled, which only the bar's title reads.
    @State
    private var scroll = IosPageScroll()

    public init(
        workId: String,
        back: Text
    ) {
        self.workId = workId
        self.back = back
    }

    public nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.workId == rhs.workId && lhs.back == rhs.back
    }

    /// What the reads have answered, or why one failed.
    private func state(of reader: WorkPageReader) -> DetailReadState<WorkPageValue> {
        let read = reader.state
        if let value = read.value { return .read(value) }
        if let error = read.error { return .failed(error) }
        return read.delivered ? .missing : .reading
    }

    public var body: some View {
        let reader = reading.reader(for: library)
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            IosDetailScreen(back: back) {
                EmptyView()
            } reading: {
                let state = state(of: reader)
                return (barSubject(state), content(state, retry: reader.retry))
            } nowPlaying: {
                IosNowPlayingBarContainer()
            }
        }
        .onAppear { reader.show(workId) }
        .onChange(of: workId) { reader.show(workId) }
        .onDisappear { reader.close() }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func content(
        _ state: DetailReadState<WorkPageValue>,
        retry: @escaping () -> Void
    ) -> some View {
        switch state {
        case .reading, .missing:
            EmptyView()
        case .failed(let error):
            DetailReadFailure(
                title: Text("Could not load this work"),
                error: error,
                retry: retry
            )
        case .read(let detail):
            TrackMenuHost { opener in page(detail, opener: opener) }
        }
    }

    /// The work in the bar, once the page has read it.
    private func barSubject(_ state: DetailReadState<WorkPageValue>) -> IosBarSubject? {
        guard case .read(let detail) = state else { return nil }
        return IosBarSubject(
            name: detail.work.title,
            picture: .cover(detail.work.representativeCover.map(ImageContent.libraryImage)),
            scroll: scroll
        )
    }

    private func page(_ detail: WorkPageValue, opener: TrackMenuOpener) -> some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            IosLibraryRow(
                title: detail.work.title,
                subtitle: detail.work.composerNames,
                art: .cover(detail.work.representativeCover.map(ImageContent.libraryImage)),
                action: nil
            )
            .iosPageHeader(scroll)
            if detail.sections.childWorkCount > 0 {
                IosListHeading(Text("Works"))
                ForEach(detail.parts, id: \.workId) { work in
                    IosLibraryRow(
                        title: work.title,
                        subtitle: work.composerNames,
                        art: .cover(work.representativeCover.map(ImageContent.libraryImage))
                    ) {
                        open(.work(id: work.workId))
                    }
                }
            }
            if detail.sections.releaseCount > 0 {
                IosListHeading(Text("Releases"))
                ForEach(detail.releases, id: \.releaseId) { release in
                    IosLibraryRow(
                        title: release.albumTitle,
                        subtitle: release.metadataText,
                        art: .cover(release.cover.map(ImageContent.libraryImage))
                    ) {
                        open(.album(id: release.albumId))
                    }
                }
            }
            if detail.sections.trackCount > 0 {
                IosListHeading(Text("Recordings"))
                ForEach(detail.tracks) { track in
                    TrackRow(listed: track, opener: opener, tap: .opensAlbum)
                }
            }
        }
    }
}

/// Constructs the reader once the page receives its library.
@MainActor
private final class WorkPageReading {
    private var current: WorkPageReader?

    func reader(for library: Library) -> WorkPageReader {
        if let current { return current }
        let reader = WorkPageReader(library: library)
        current = reader
        return reader
    }
}
