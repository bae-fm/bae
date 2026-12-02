import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("PersonPageContainer")

/// A person's page, for an artist, a composer or any credited person: the
/// person's header, bio, the sections their page has and their links. Each
/// concern is a live read of its own: the header, the sections with their
/// counts, the rows of each section, and the bio and links in the library's
/// language.
struct PersonPageContainer: View {
    let personId: String
    let back: Text

    @Environment(Library.self)
    private var library

    var body: some View {
        DetailReadContainer(id: personId, open: library.personReads.head) { state, retry in
            PersonPage(state: state, retry: retry, back: back)
        }
    }
}

/// What the page opens over itself: nothing, or one step of an edit or a
/// merge.
private enum PersonTask: Equatable {
    case none
    /// The Edit artist sheet.
    case editing
    /// The sheet that finds the other artist of a merge.
    case pickingMerge
    /// The alert that asks which name the merge with `other` keeps.
    case confirmingMerge(other: BridgeArtistSummary)
}

/// The page as its header read answered, with what its More menu opens.
private struct PersonPage: View {
    let state: DetailReadState<BridgePersonHead>
    let retry: () -> Void
    let back: Text

    /// How far the page has scrolled, which only the bar's title reads.
    @State
    private var scroll = IosPersonScroll()
    /// The link whose "Open link?" question waits for an answer.
    @State
    private var asked: BridgeWebLink?

    @State
    private var task = PersonTask.none

    @Environment(\.openURL)
    private var openURL
    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        IosDetailScreen(
            back: back,
            person: barPerson
        ) {
            if case .read = state {
                IosMoreMenu {
                    Button("Edit…") { task = .editing }
                    Button("Merge…") { task = .pickingMerge }
                }
            }
        } content: {
            switch state {
            case .reading, .missing:
                EmptyView()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load this person"),
                    error: error,
                    retry: retry
                )
            case .read(let head):
                PersonPageReads(head: head, scroll: scroll, openLink: open)
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        .sheet(isPresented: isShown(.editing)) {
            if case .read(let head) = state {
                ArtistEditSheet(artistId: head.artistId, name: head.name, picture: head.picture)
            }
        }
        .sheet(isPresented: isShown(.pickingMerge)) {
            if case .read(let head) = state {
                ArtistMergeSheet(artistId: head.artistId, name: head.name) { other in
                    task = .confirmingMerge(other: other)
                }
            }
        }
        .overlay {
            if case .read(let head) = state, case .confirmingMerge(let other) = task {
                ArtistMergeAlert(
                    name: head.name,
                    other: other,
                    isPresented: isShown(task),
                    onMerge: { merge(head, with: other, keeping: $0) }
                )
            }
        }
        .overlay {
            if let link = asked {
                OpenLinkAlert(
                    url: link.url,
                    isPresented: Binding(
                        get: { asked != nil },
                        set: { if !$0 { asked = nil } }
                    ),
                    onOpen: { visit(link) }
                )
            }
        }
    }

    /// The person in the bar, once the page has read its header.
    private var barPerson: IosBarPerson? {
        guard case .read(let head) = state else { return nil }
        return IosBarPerson(
            name: head.name,
            picture: head.picture.map(ImageContent.libraryImage),
            scroll: scroll
        )
    }

    /// Whether `shown` is the page's task, and closing it ends the task.
    private func isShown(_ shown: PersonTask) -> Binding<Bool> {
        Binding(
            get: { task == shown },
            set: { if !$0, task == shown { task = .none } }
        )
    }

    private func merge(
        _ head: BridgePersonHead,
        with other: BridgeArtistSummary,
        keeping kept: BridgeKeptName
    ) {
        let merge = library.artistWrites.merge
        let (artistId, otherId) = (head.artistId, other.artistId)
        messages.perform("merge artist \(artistId) with \(otherId)") {
            try await merge(artistId, otherId, kept)
        }
    }

    /// Open the address `link` goes to. An address core handed over that is no
    /// address is a bug.
    private func visit(_ link: BridgeWebLink) {
        guard let url = URL(string: link.url) else {
            bugReports.reportAndTell(
                "open a person's link",
                detail: "core handed over a link whose address is no URL",
                messages: messages,
                logger: logger
            )
            return
        }
        openURL(url)
    }

    private func open(_ link: BridgeWebLink) {
        if link.opensAtOnce {
            visit(link)
        }
        else {
            asked = link
        }
    }
}

/// The question a link to a site that does not open at once asks: Open link?,
/// with the address it goes to, Cancel and Open.
struct OpenLinkAlert: View {
    let url: String
    @Binding
    var isPresented: Bool
    let onOpen: () -> Void

    var body: some View {
        IosAlert(
            Text("Open link?"),
            message: Text("The link goes to \(url)"),
            isPresented: $isPresented,
            buttons: [
                IosAlertButton(Text("Cancel")),
                IosAlertButton(Text("Open"), preferred: true, action: onOpen),
            ]
        )
    }
}

/// The page's body: the header read's person with the reads of the bio and
/// links the page shows and of the sections the page has.
private struct PersonPageReads: View {
    let head: BridgePersonHead
    let scroll: IosPersonScroll
    let openLink: (BridgeWebLink) -> Void

    @Environment(Library.self)
    private var library
    /// The language of this iPhone, which decides the bio and links the page
    /// shows when the library has it.
    @Environment(\.locale)
    private var locale

    var body: some View {
        LiveReadContainer(
            key: [head.artistId, locale.identifier(.bcp47)],
            open: { try library.personReads.shownText(head.artistId, locale.identifier(.bcp47)) }
        ) { shown, retryShown in
            LiveReadContainer(
                key: head.artistId,
                open: { library.personReads.sections(head.artistId, Self.tilesPerRow) }
            ) { sections, retrySections in
                if let failure = shown.failure ?? sections.failure {
                    DetailReadFailure(
                        title: Text("Could not load this person"),
                        error: failure,
                        retry: {
                            retryShown()
                            retrySections()
                        }
                    )
                }
                else {
                    IosPersonPage(
                        head: head,
                        shown: shown.value,
                        scroll: scroll,
                        openLink: openLink
                    ) {
                        if let sections = sections.value {
                            PersonSections(artistId: head.artistId, sections: sections.sections)
                        }
                    }
                }
            }
        }
    }

    /// A phone page lists each section's albums as rows, one tile to a row.
    private static var tilesPerRow: UInt64 { 1 }
}

extension LiveReadState {
    /// The value the read last answered, nil until it has.
    fileprivate var value: Value? {
        if case .read(let value) = self {
            value
        }
        else {
            nil
        }
    }

    /// Why the read failed, nil while it has not.
    fileprivate var failure: DisplayError? {
        if case .failed(let error) = self {
            error
        }
        else {
            nil
        }
    }
}
