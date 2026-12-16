import AppKit
import BaeKit
import BaeKitServices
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
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.locale)
    private var locale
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
    /// The sidebar's width: its links' 150-point column and the 24 points
    /// the board pads it on the right, where the page's menu ends.
    private static var sidebarWidth: CGFloat { 174 }

    public var body: some View {
        // The clear base keeps the card's size while no value has arrived.
        ZStack(alignment: .topLeading) {
            Color.clear
            if let seeAll = session.seeAll, seeAll.personId == personId {
                MacPersonSeeAll(seeAll: seeAll)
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
                tilesPerRow: UInt64(columns),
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
                            .padding(
                                .bottom,
                                reader.shownText?.bio == nil
                                    ? ThemeSpace.section : ThemeSpace.edge
                            )
                        bio
                        ForEach(reader.sections ?? [], id: \.kind) { section in
                            MacPersonSection(
                                personId: head.personId,
                                personName: head.name,
                                section: section,
                                columns: columns,
                                reads: library.personReads,
                                onError: { [uiStore] in uiStore.showError($0) }
                            )
                            .id(head.personId)
                        }
                    }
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
                        MacMoreMenu(label: Text("More")) {
                            PersonMenu(onEdit: edit, onMerge: merge)
                        }
                        .offset(y: -6)
                        .accessibilitySortPriority(1)
                    }
                    .frame(width: Self.sidebarWidth)
                    // The board lists the sidebar before the page's text.
                    .accessibilityElement(children: .contain)
                    .accessibilitySortPriority(1)
                }
                .accessibilityElement(children: .contain)
                .collapsesLibraryHeading()
            }
        }
    }

    private func header(_ head: BridgePersonHead) -> some View {
        HStack(spacing: ThemeSpace.section) {
            Artwork(
                imageRef: head.picture,
                pointSize: Self.pictureSize,
                cornerRadius: nil
            )
            .frame(width: Self.pictureSize, height: Self.pictureSize)
            .clipShape(Circle())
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

    @ViewBuilder
    private var bio: some View {
        if let bio = reader.shownText?.bio {
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                MacCutText(text: bio.text, lines: 4)
                Text(bio.source.credit)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textTertiary)
            }
            .frame(maxWidth: 620, alignment: .leading)
            .padding(.bottom, ThemeSpace.section)
        }
    }

    /// Open the editor sheet on the window.
    private func edit() {
        let personId = personId
        uiStore.presentSheet { close in
            MacPersonEditor(
                personId: personId,
                onClose: close
            )
            .background(Theme.surfaceElevated)
        }
    }

    /// Open the merge sheet on the window.
    private func merge() {
        guard let name = reader.head?.name else { return }
        let personId = personId
        uiStore.presentSheet { close in
            MacPersonMerge(
                personId: personId,
                personName: name,
                onClose: close
            )
        }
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
            using: { NSWorkspace.shared.open($0) }
        )
    }
}
