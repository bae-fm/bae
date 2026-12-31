import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import OSLog
import PageHeading
import SwiftUI

/// A person's page, for an artist, a composer or any other credited person:
/// the round picture and name, the bio, the person's links down the right,
/// and the sections that apply, each with its count. A section's See all
/// shows its whole list in the page's place.
public struct MacPersonPage: View {
    @CountsBody(MacPersonPage.self)
    private var countsBody

    let personId: String

    public init(personId: String) {
        self.personId = personId
    }

    @Environment(Library.self)
    private var library
    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(UiStore.self)
    private var uiStore
    @Environment(PersonEditorReads.self)
    private var editorReads
    @Environment(PersonSources.self)
    private var sources
    @Environment(\.commandCount)
    private var commandCount
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.locale)
    private var locale
    @Environment(\.openURL)
    private var openURL
    @State
    private var reader = PersonPageReader()
    @State
    private var pendingLink: BridgeWebLink?
    /// How many tiles a row of the page's column holds; zero until the
    /// column has a width. The column's width itself reaches no state, so a
    /// resize reruns the page only when it changes this count.
    @State
    private var columns = 0

    private static var pictureSize: CGFloat { 120 }
    private static var sidebarWidth: CGFloat { 174 }

    public var body: some View {
        // The clear base keeps the card's size while no value has arrived.
        ZStack(alignment: .topLeading) {
            Color.clear
            if let seeAll = session.seeAll, seeAll.personId == personId {
                MacPersonSeeAll(
                    seeAll: seeAll,
                    headReader: reader.headReader,
                    list: reader.expandedList,
                    columns: reader.fullWidthColumns
                )
                .id(seeAll.section)
                .id(personId)
                .onDisappear { reader.expand(nil) }
            }
            else {
                page
            }
        }
        .readTask(id: personId) {
            reader.open(
                personId: personId,
                deviceLanguage: locale.identifier(.bcp47),
                reads: library.personReads,
                onError: { [uiStore] in uiStore.showError($0) }
            )
        }
        .readTask(id: SectionsRead(personId: personId, columns: columns)) {
            guard columns > 0 else { return }
            reader.openSections(
                personId: personId,
                albumLayout: .tiles(perRow: UInt64(columns)),
                reads: library.personReads,
                onError: { [uiStore] in uiStore.showError($0) }
            )
        }
        .onDisappear { reader.close() }
        .macAlert(item: $pendingLink) { link in
            OpenLinkConfirmation.alert(for: link) { open(link) }
        }
        .countsLayout(countsBody)
    }

    private struct SectionsRead: Hashable {
        // periphery:ignore - a `.readTask(id:)` identity: compared, never read.
        let personId: String
        // periphery:ignore - a `.readTask(id:)` identity: compared, never read.
        let columns: Int
    }

    @ViewBuilder
    private var page: some View {
        if let head = reader.head {
            ScrollView {
                HStack(alignment: .top, spacing: ThemeSpace.page) {
                    LazyVStack(
                        alignment: .leading,
                        spacing: 0,
                        pinnedViews: [.sectionHeaders]
                    ) {
                        // The bio follows the header closer than a section
                        // does.
                        header(head)
                            .id(PersonPagePlace.header)
                            .keptRow(id: PersonPagePlace.header)
                            .padding(
                                .bottom,
                                headSourcesShown
                                    ? ThemeSpace.edge : ThemeSpace.section
                            )
                        bio
                            .id(PersonPagePlace.bio)
                            .keptRow(id: PersonPagePlace.bio)
                        if let notice = reader.listing?.notice {
                            listsNotice(notice)
                                .id(PersonPagePlace.listsNotice)
                                .keptRow(id: PersonPagePlace.listsNotice)
                        }
                        ForEach(reader.sections ?? [], id: \.kind) { section in
                            MacPersonSection(
                                personId: personId,
                                section: section,
                                columns: columns,
                                reads: library.personReads,
                                onError: { [uiStore] in uiStore.showError($0) }
                            ) { seeAll, list in
                                reader.expand(list)
                                session.openSeeAll(seeAll)
                            }
                        }
                    }
                    .keptSections((reader.sections ?? []).map(\.kind))
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .onGeometryChange(for: Int.self) {
                        $0.size.width > 0
                            ? MacArtistAlbumGrid.columns(in: $0.size.width)
                            : 0
                    } action: {
                        columns = $0
                    }
                    // The page's menu sits over the sidebar's top right
                    // corner, level with the first link.
                    ZStack(alignment: .topTrailing) {
                        MacSiteLinks(
                            links: (reader.shownText?.links ?? [])
                                .map { link in
                                    MacSiteLink(
                                        mark: SiteMarkKind(site: link.site),
                                        name: link.site.name,
                                        id: link.url,
                                        open: { request(link) }
                                    )
                                }
                        )
                        .frame(maxWidth: .infinity, alignment: .leading)
                        MacMoreMenu(
                            items: MacLibraryPersonMenu(
                                reader: reader,
                                reads: editorReads,
                                uiStore: uiStore
                            )
                        )
                        .equatable()
                        .offset(y: -6)
                        .accessibilitySortPriority(1)
                    }
                    .frame(width: Self.sidebarWidth)
                    // The board lists the sidebar before the page's text.
                    .accessibilityElement(children: .contain)
                    .accessibilitySortPriority(1)
                }
                // See all uses the whole width, including the sidebar's room.
                .onGeometryChange(for: Int?.self) {
                    $0.size.width > 0
                        ? MacArtistAlbumGrid.columns(in: $0.size.width) : nil
                } action: {
                    reader.measureFullWidth(columns: $0)
                }
                .accessibilityElement(children: .contain)
                .collapsesLibraryHeading()
            }
            // The row on top stays where it is as rows and sections above it
            // come and go.
            .keepsTopRow(
                staysAtTop: false,
                reading: { nil },
                revision: { reader.listing }
            )
            // The lightbox shows the pictures of the person whose page this
            // is. A merge or a removal that syncs from another device gives
            // the page another person's head, or none, under the same id.
            .onChange(of: head.personId) { uiStore.closePersonLightbox() }
            .onDisappear { uiStore.closePersonLightbox() }
        }
    }

    /// Whether the head shows anything under its header: the bio, or the
    /// notice about data from Discogs.
    private var headSourcesShown: Bool {
        reader.shownText?.bio != nil || reader.shownText?.discogsPage != nil
    }

    @ViewBuilder
    private var bio: some View {
        if headSourcesShown {
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                if let bio = reader.shownText?.bio {
                    MacCutText(text: bio.text, lines: 4)
                    if let credit = bio.source.credit {
                        Text(credit)
                            .themeText(.detail)
                            .foregroundStyle(Theme.textTertiary)
                    }
                }
                if let page = reader.shownText?.discogsPage {
                    MacDiscogsDataNotice(page: page)
                }
            }
            .frame(maxWidth: 620, alignment: .leading)
            .padding(.bottom, ThemeSpace.section)
        }
    }

    /// What the page says above its sections where the lists of what the
    /// catalogs list for the person are not saved whole.
    private func listsNotice(_ notice: BridgeListsNotice) -> some View {
        Group {
            switch notice {
            case .fetching(let share):
                HStack(spacing: ThemeSpace.related) {
                    MacProgressRing(share.map(RingShare.fixed) ?? .turning)
                    Text(verbatim: notice.words)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            case .unreachable, .noRecord:
                MacNote(Text(verbatim: notice.words))
            }
        }
        .padding(.bottom, ThemeSpace.section)
    }

    /// A link to a site bae names opens at once; any other asks first.
    private func request(_ link: BridgeWebLink) {
        if link.opensAtOnce {
            open(link)
        }
        else {
            pendingLink = link
        }
    }

    private func open(_ link: BridgeWebLink) {
        CoreAddress.open(
            link.url,
            operation: "open a person's link",
            reporting: (Logger.bae("MacPersonPage"), bugReports),
            showFailure: { uiStore.showError($0) },
            using: { openURL($0) }
        )
    }
}

extension MacPersonPage {
    private func header(_ head: BridgePersonHead) -> some View {
        HStack(spacing: ThemeSpace.section) {
            if head.opensPictures() {
                Button {
                    presentPictures(of: head)
                } label: {
                    picture(head)
                }
                .buttonStyle(.accentRound)
                .accessibilityLabel(Text(verbatim: head.name))
            }
            else {
                picture(head)
            }
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(head.name)
                    .themeText(.title)
                    .lineLimit(2)
                    .padding(.bottom, ThemeSpace.inline)
                if let names = head.alsoKnownAs {
                    Text(
                        "Also known as \(ListFormatter.localizedString(byJoining: names.map(\.name)))"
                    )
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                }
            }
        }
    }

    private func picture(_ head: BridgePersonHead) -> some View {
        Artwork(
            imageRef: head.picture,
            pointSize: Self.pictureSize,
            cornerRadius: nil
        )
        .frame(width: Self.pictureSize, height: Self.pictureSize)
        .clipShape(Circle())
    }

    /// The person's pictures in the lightbox, on their main one.
    private func presentPictures(of head: BridgePersonHead) {
        let uiStore = uiStore
        let lightbox = PersonLightbox(
            personId: head.personId,
            name: head.name,
            sources: sources,
            counting: commandCount,
            onFailure: { error in
                uiStore.closePersonLightbox()
                uiStore.showError(error)
            }
        )
        uiStore.presentLightbox(.person(lightbox))
        lightbox.open()
    }
}
