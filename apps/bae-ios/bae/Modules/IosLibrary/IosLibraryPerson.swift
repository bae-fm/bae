import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("IosLibraryPerson")

/// A person's page, for an artist, a composer or any credited person: the
/// person's header, bio, the sections their page has and their links. Each
/// concern is a live read of its own: the header, the sections with their
/// counts, the rows of each section, and the bio and links in the library's
/// language. While the page shows, core hears that the person's page is open.
public struct IosLibraryPerson: View {
    @CountsBody(IosLibraryPerson.self)
    private var countsBody

    let personId: String
    let back: Text

    public init(
        personId: String,
        back: Text
    ) {
        self.personId = personId
        self.back = back
    }

    @Environment(Library.self)
    private var library
    /// Says to core that the page is open, while kept.
    @State
    private var openPage: (any Sendable)?

    public var body: some View {
        DetailReadContainer(id: personId, open: library.personReads.head) { state, retry in
            PersonPage(state: state, retry: retry, back: back)
        }
        .onAppear { openPage = library.personReads.openPage(personId) }
        .onChange(of: personId) { _, shown in
            openPage = library.personReads.openPage(shown)
        }
        .onDisappear { openPage = nil }
        .countsLayout(countsBody)
    }
}

/// What the page opens over itself: nothing, the editor or the merge.
private enum PersonTask: Equatable {
    case none
    /// The Edit sheet.
    case editing
    /// The Merge sheet, which finds the other person and confirms the merge.
    case merging
}

/// The page as its header read answered, with what its More menu opens.
private struct PersonPage: View {
    @CountsBody(PersonPage.self)
    private var countsBody

    let state: DetailReadState<BridgePersonHead>
    let retry: () -> Void
    let back: Text

    /// How far the page has scrolled, which only the bar's title reads.
    @State
    private var scroll = IosPageScroll()
    /// The link whose "Open link?" question waits for an answer.
    @State
    private var asked: BridgeWebLink?

    @State
    private var task = PersonTask.none
    /// The person's pictures over the page, while they show.
    @State
    private var lightbox: PersonLightbox?

    @Environment(\.openURL)
    private var openURL
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports
    @Environment(PersonSources.self)
    private var sources
    @Environment(\.commandCount)
    private var commandCount

    var body: some View {
        IosDetailScreen(
            back: back,
            subject: barSubject,
            keepsTopRowOfLists: true
        ) {
            if case .read = state {
                IosMoreMenu {
                    Button("Edit…") { task = .editing }
                    Button("Merge…") { task = .merging }
                }
            }
        } content: {
            switch state {
            case .reading:
                EmptyView()
            case .missing:
                PersonUnavailable()
            case .failed(let error):
                DetailReadFailure(
                    title: Text("Could not load this person"),
                    error: error,
                    retry: retry
                )
            case .read(let head):
                PersonPageReads(
                    head: head,
                    scroll: scroll,
                    openPictures: { openPictures(of: head) },
                    openLink: open
                )
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        // A sheet over a person who left the library has nothing to edit or
        // merge, so the task ends with them.
        .onChange(of: isMissing) { _, missing in
            if missing {
                task = .none
            }
        }
        // The pictures are the person's the page shows, so they close as the
        // page changes to another person or loses its own.
        .onChange(of: shownPersonId) { lightbox = nil }
        .environmentCover(item: $lightbox) { IosPersonLightbox(lightbox: $0) }
        .environmentSheet(isPresented: isShown(.editing)) {
            if case .read(let head) = state {
                IosLibraryPersonEdit(head: head)
            }
        }
        .environmentSheet(isPresented: isShown(.merging)) {
            if case .read(let head) = state {
                PersonMergeSheet(personId: head.personId, name: head.name)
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
        .countsLayout(countsBody)
    }

    /// The person whose head the page shows; nil without one.
    private var shownPersonId: String? {
        guard case .read(let head) = state else { return nil }
        return head.personId
    }

    private func openPictures(of head: BridgePersonHead) {
        lightbox = PersonLightbox(
            personId: head.personId,
            name: head.name,
            sources: sources,
            counting: commandCount
        )
    }

    private var isMissing: Bool {
        if case .missing = state {
            true
        }
        else {
            false
        }
    }

    /// The person in the bar, once the page has read its header.
    private var barSubject: IosBarSubject? {
        guard case .read(let head) = state else { return nil }
        return IosBarSubject(
            name: head.name,
            picture: .picture(head.picture.map(ImageContent.libraryImage)),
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

    /// Open the address `link` goes to. An address core handed over that is no
    /// address is a bug.
    private func visit(_ link: BridgeWebLink) {
        CoreAddress.open(
            link.url,
            operation: "open a person's link",
            reporting: (logger, bugReports),
            showFailure: { messages.show($0) },
            using: { openURL($0) }
        )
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

/// What a screen of a person says once the person left the library.
struct PersonUnavailable: View {
    @CountsBody(PersonUnavailable.self)
    private var countsBody

    var body: some View {
        IosContentUnavailable(Text("This person is not in your library anymore."))
            .iosFillsScreen()
            .countsLayout(countsBody)
    }
}

/// The question a link to a site that does not open at once asks: Open link?,
/// with the address it goes to, Cancel and Open.
struct OpenLinkAlert: View {
    @CountsBody(OpenLinkAlert.self)
    private var countsBody

    let url: String
    @Binding
    var isPresented: Bool
    let onOpen: () -> Void

    var body: some View {
        IosAlert(
            String(localized: "Open link?"),
            message: String(localized: "The link goes to \(url)"),
            isPresented: $isPresented,
            buttons: [
                IosAlertButton(String(localized: "Cancel")),
                IosAlertButton(String(localized: "Open"), preferred: true, action: onOpen),
            ]
        )
        .countsLayout(countsBody)
    }
}

/// The page's body: the header read's person with the reads of the bio and
/// links the page shows and of the sections the page lists.
private struct PersonPageReads: View {
    @CountsBody(PersonPageReads.self)
    private var countsBody

    let head: BridgePersonHead
    let scroll: IosPageScroll
    let openPictures: () -> Void
    let openLink: (BridgeWebLink) -> Void

    @Environment(Library.self)
    private var library
    /// The language of this iPhone, which decides the bio and links the page
    /// shows when the library has it.
    @Environment(\.locale)
    private var locale

    var body: some View {
        LiveReadContainer(
            key: [head.personId, locale.identifier(.bcp47)],
            open: { try library.personReads.shownText(head.personId, locale.identifier(.bcp47)) }
        ) { shown, retryShown in
            LiveReadContainer(
                key: head.personId,
                open: { library.personReads.listing(head.personId, .rows) }
            ) { listing, retryListing in
                if let failure = shown.failure ?? listing.failure {
                    DetailReadFailure(
                        title: Text("Could not load this person"),
                        error: failure,
                        retry: {
                            retryShown()
                            retryListing()
                        }
                    )
                }
                else {
                    IosPersonPage(
                        head: head,
                        shown: shown.value,
                        notice: listing.value?.notice,
                        scroll: scroll,
                        openPictures: openPictures,
                        openLink: openLink
                    ) {
                        if let listing = listing.value {
                            PersonSections(personId: head.personId, sections: listing.sections)
                        }
                    }
                    .keptSections((listing.value?.sections ?? []).map(\.kind))
                }
            }
        }
        .countsLayout(countsBody)
    }
}
