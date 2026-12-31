import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

/// A person's page for an artist, a composer or any credited person: the
/// header, a round picture, which opens the person's pictures
/// (`openPictures`) when there can be any, beside the name with the "Also known
/// as" line under it when core hands one over, then the bio in secondary text with More
/// and its source, then the `notice` about the catalogs' lists when core gives
/// one, the page's `sections`, each a `Section` whose header
/// is a pinned `IosListHeading`, and last the person's links as rows. `shown`
/// is the text core says the page shows, nil until it has answered. The page
/// writes its header's height, the head's and the bio's, to `scroll`, which the bar's subject title
/// compares with how far the page has scrolled.
public struct IosPersonPage<Sections: View>: View {
    @CountsBody(IosPersonPage.self)
    private var countsBody

    private let head: BridgePersonHead
    private let shown: BridgePersonShownText?
    private let notice: BridgeListsNotice?
    private let scroll: IosPageScroll
    private let openPictures: () -> Void
    private let openLink: (BridgeWebLink) -> Void
    private let sections: Sections

    /// The side of the header's round picture.
    private static var pictureSide: CGFloat { 96 }

    public init(
        head: BridgePersonHead,
        shown: BridgePersonShownText?,
        notice: BridgeListsNotice? = nil,
        scroll: IosPageScroll,
        openPictures: @escaping () -> Void,
        openLink: @escaping (BridgeWebLink) -> Void,
        @ViewBuilder sections: () -> Sections
    ) {
        self.head = head
        self.shown = shown
        self.notice = notice
        self.scroll = scroll
        self.openPictures = openPictures
        self.openLink = openLink
        self.sections = sections()
    }

    public var body: some View {
        LazyVStack(alignment: .leading, spacing: 0, pinnedViews: [.sectionHeaders]) {
            // The page's header, which the bar's title follows as it scrolls
            // away: the head and the bio.
            VStack(alignment: .leading, spacing: 0) {
                header
                if let bio = shown?.bio {
                    IosPersonBio(bio: bio.text)
                    // Discogs' notice below credits a bio that came from it.
                    if bio.source != .discogs {
                        Text("From \(bio.source.name)")
                            .themeText(.detail)
                            .foregroundStyle(Theme.textTertiary)
                            .padding(.top, ThemeSpace.inline)
                            .padding(.horizontal, ThemeSpace.edge)
                    }
                }
                if let page = shown?.discogsPage {
                    IosDiscogsDataNotice(page: page)
                }
            }
            .iosPageHeader(scroll)
            if let notice {
                IosPersonListsNotice(notice: notice)
            }
            sections
            if let links = shown?.links {
                Section {
                    ForEach(Array(links.enumerated()), id: \.offset) { _, link in
                        linkRow(link)
                    }
                } header: {
                    IosListHeading(Text("Links"), pinned: true)
                }
            }
        }
        .padding(.bottom, ThemeSpace.section)
        .countsLayout(countsBody)
    }

    private var header: some View {
        HStack(spacing: ThemeSpace.edge) {
            picture
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(verbatim: head.name)
                    .themeText(.title)
                    .foregroundStyle(Theme.textPrimary)
                    .multilineTextAlignment(.leading)
                    .accessibilityAddTraits(.isHeader)
                if let alsoKnownAs = head.alsoKnownAs {
                    Text("Also known as \(alsoKnownAs.map(\.name).joined(separator: " · "))")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.top, ThemeSpace.related)
        .padding(.horizontal, ThemeSpace.edge)
    }

    /// The round picture, which opens the person's pictures when there can be
    /// any.
    @ViewBuilder
    private var picture: some View {
        let artwork = Artwork(head.picture.map(ImageContent.libraryImage), round: true)
            .frame(width: Self.pictureSide, height: Self.pictureSide)
        if head.opensPictures() {
            Button(action: openPictures) {
                artwork.contentShape(Circle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Text(verbatim: head.name))
        }
        else {
            artwork.accessibilityHidden(true)
        }
    }

    private func linkRow(_ link: BridgeWebLink) -> some View {
        let site = link.site
        return Button {
            openLink(link)
        } label: {
            HStack(spacing: ThemeSpace.group) {
                SiteMark(site)
                Text(verbatim: site.name)
                Spacer(minLength: 0)
            }
            .themeText(.body)
            .foregroundStyle(Theme.accent)
            .padding(.vertical, ThemeSpace.compact)
            .padding(.horizontal, ThemeSpace.edge)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityRemoveTraits(.isButton)
        .accessibilityAddTraits(.isLink)
    }
}

/// What the page says above its sections where the lists of what the catalogs
/// list for the person are not saved whole, on the headings' edge: while bae
/// fetches them, a ring beside the words that fills with how much of the lists
/// is fetched, else the words alone.
private struct IosPersonListsNotice: View {
    @CountsBody(IosPersonListsNotice.self)
    private var countsBody

    let notice: BridgeListsNotice

    var body: some View {
        Group {
            switch notice {
            case .fetching(let share):
                HStack(spacing: ThemeSpace.related) {
                    IosProgressRing(share.map(RingShare.fixed) ?? .turning)
                    words
                }
            case .unreachable, .noRecord:
                words
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.top, ThemeSpace.section)
        .padding(.horizontal, ThemeSpace.edge)
        .countsLayout(countsBody)
    }

    private var words: some View {
        Text(verbatim: notice.words)
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .multilineTextAlignment(.leading)
    }
}

/// A person's bio in secondary text: four lines, then More, which shows the
/// whole of a bio that is longer.
private struct IosPersonBio: View {
    @CountsBody(IosPersonBio.self)
    private var countsBody

    let bio: String

    @State
    private var isExpanded = false
    @State
    private var fullHeight: CGFloat = 0
    @State
    private var shownHeight: CGFloat = 0

    /// The lines of a bio that More has not opened.
    private static var lines: Int { 4 }

    private var isTruncated: Bool { fullHeight > shownHeight + 1 }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            bioText
            if isTruncated, !isExpanded {
                Button {
                    isExpanded = true
                } label: {
                    Text("More")
                        .themeText(.body)
                        .foregroundStyle(Theme.accent)
                }
                .buttonStyle(.plain)
            }
        }
        .padding(.top, ThemeSpace.edge)
        .padding(.horizontal, ThemeSpace.edge)
        .countsLayout(countsBody)
    }

    private var bioText: some View {
        Text(verbatim: bio)
            .themeText(.body)
            .foregroundStyle(Theme.textSecondary)
            .lineLimit(isExpanded ? nil : Self.lines)
            .multilineTextAlignment(.leading)
            .frame(maxWidth: .infinity, alignment: .leading)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: {
                shownHeight = $0
            }
            .background {
                Text(verbatim: bio)
                    .themeText(.body)
                    .fixedSize(horizontal: false, vertical: true)
                    .hidden()
                    .onGeometryChange(for: CGFloat.self) {
                        $0.size.height
                    } action: {
                        fullHeight = $0
                    }
                    .accessibilityHidden(true)
            }
    }
}
