import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A work's page: the work's row, its parts, the releases that perform it
/// and the recordings of it, each opening its page.
public struct WorkPageContainer: View {
    @CountsBody(WorkPageContainer.self)
    private var countsBody

    let workId: String
    let back: Text

    @Environment(Library.self)
    private var library
    /// The page's five reads, which show the work in place.
    @State
    private var reader: WorkPageReader?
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

    /// What the reads have answered, or why one failed.
    private var state: DetailReadState<WorkPageValue> {
        guard let read = reader?.state else { return .reading }
        if let value = read.value { return .read(value) }
        if let error = read.error { return .failed(error) }
        return read.delivered ? .missing : .reading
    }

    public var body: some View {
        // A view that is always there carries the reads: SwiftUI runs no task
        // on the empty view a page draws while it reads.
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            IosDetailScreen(back: back, subject: barSubject(state)) {
                EmptyView()
            } content: {
                switch state {
                case .reading, .missing:
                    EmptyView()
                case .failed(let error):
                    DetailReadFailure(
                        title: Text("Could not load this work"),
                        error: error,
                        retry: { reader?.retry() }
                    )
                case .read(let detail):
                    TrackMenuHost { opener in page(detail, opener: opener) }
                }
            } nowPlaying: {
                IosNowPlayingBarContainer()
            }
        }
        .onAppear { show() }
        .onChange(of: workId) { show() }
        .onDisappear { reader?.close() }
        .countsLayout(countsBody)
    }

    private func show() {
        let reader = reader ?? WorkPageReader(library: library)
        self.reader = reader
        reader.show(workId)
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
