import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A work's page: the work's row, its parts, the releases that perform it
/// and the recordings of it, each opening its page.
public struct IosLibraryWork: View, Equatable {
    @CountsBody(IosLibraryWork.self)
    private var countsBody

    let workId: String
    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(BugReports.self)
    private var bugReports
    /// The page's five reads, which show the work in place.
    @State
    private var reading = DetailReaderBox<WorkPageReader>()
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

    public var body: some View {
        let reader = reading.reader {
            WorkPageReader(library: library, bugReporter: bugReports)
        }
        IosDetailScreen(back: back, scroll: scroll) {
            reader.navigationWork.map { work in
                IosBarSubject(
                    name: work.title,
                    picture: .cover(work.representativeCover.map(ImageContent.libraryImage)),
                    scroll: scroll
                )
            }
        } content: {
            WorkPageContent(reader: reader, scroll: scroll)
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        .iosTrackMenuPresentation()
        .readTaskOnAppearance(id: workId) { reader.show(workId) }
        .task {
            await Task.untilCancelled()
            reader.close()
        }
        .countsLayout(countsBody)
    }
}

/// The work's page under its bar, which reads all five reads.
private struct WorkPageContent: View {
    @CountsBody(WorkPageContent.self)
    private var countsBody

    let reader: WorkPageReader
    let scroll: IosPageScroll

    @Environment(\.openLibraryRoute)
    private var open
    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        content
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var content: some View {
        switch DetailReadState(reader.state) {
        case .reading:
            EmptyView()
        case .missing:
            IosContentUnavailable(Text("This work is not in your library anymore."))
                .iosFillsScreen()
        case .failed(let error):
            DetailReadFailure(
                title: Text("Could not load this work"),
                error: error,
                retry: reader.retry
            )
        case .read(let detail):
            TrackMenuOpenerHost { opener in page(detail, opener: opener) }
        }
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
                        subtitle: release.metadataText(reportingTo: bugReports),
                        art: .cover(release.cover.map(ImageContent.libraryImage))
                    ) {
                        open(.album(id: release.albumId))
                    }
                }
            }
            if detail.sections.trackCount > 0 {
                IosListHeading(Text("Recordings"))
                ForEach(detail.tracks) { row in
                    TrackRow(
                        listed: row.track,
                        opener: opener,
                        current: row.current,
                        tap: .opensAlbum
                    )
                }
            }
        }
    }
}
