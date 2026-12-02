import BaeKit
import SwiftUI

/// A person's page for an artist, a composer or any credited person: the
/// header, a round picture beside the name with the "Also credited as" line
/// under it when core hands one over, then the bio in secondary text with More
/// and its source, then the page's `sections`, each a `Section` whose header
/// is a pinned `IosListHeading`, and last the person's links as rows. `shown`
/// is the text core says the page shows, nil until it has answered. The page
/// writes its header's height to `scroll`, which the bar's person title
/// compares with how far the page has scrolled.
struct IosPersonPage<Sections: View>: View {
    private let head: BridgePersonHead
    private let shown: BridgePersonShownText?
    private let scroll: IosPersonScroll
    private let openLink: (BridgeWebLink) -> Void
    private let sections: Sections

    /// The side of the header's round picture.
    private static var pictureSide: CGFloat { 96 }

    init(
        head: BridgePersonHead,
        shown: BridgePersonShownText?,
        scroll: IosPersonScroll,
        openLink: @escaping (BridgeWebLink) -> Void,
        @ViewBuilder sections: () -> Sections
    ) {
        self.head = head
        self.shown = shown
        self.scroll = scroll
        self.openLink = openLink
        self.sections = sections()
    }

    var body: some View {
        LazyVStack(alignment: .leading, spacing: 0, pinnedViews: [.sectionHeaders]) {
            header
            if let bio = shown?.bio {
                IosPersonBio(bio: bio.text)
                Text("From \(bio.source.name)")
                    .themeText(.detail)
                    .foregroundStyle(Theme.textTertiary)
                    .padding(.top, ThemeSpace.inline)
                    .padding(.horizontal, ThemeSpace.edge)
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
    }

    private var header: some View {
        HStack(spacing: ThemeSpace.edge) {
            Artwork(head.picture.map(ImageContent.libraryImage), round: true)
                .frame(width: Self.pictureSide, height: Self.pictureSide)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(verbatim: head.name)
                    .themeText(.title)
                    .foregroundStyle(Theme.textPrimary)
                    .multilineTextAlignment(.leading)
                    .accessibilityAddTraits(.isHeader)
                if let alsoCreditedAs = head.alsoCreditedAs {
                    Text("Also credited as \(alsoCreditedAs.map(\.name).joined(separator: " · "))")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.top, ThemeSpace.related)
        .padding(.horizontal, ThemeSpace.edge)
        .onGeometryChange(for: CGFloat.self) {
            $0.size.height
        } action: {
            scroll.headerHeight = $0
        }
    }

    private func linkRow(_ link: BridgeWebLink) -> some View {
        let site = link.site
        return Button {
            openLink(link)
        } label: {
            HStack(spacing: ThemeSpace.group) {
                SiteMark(site)
                site.name
                Spacer(minLength: 0)
            }
            .themeText(.body)
            .foregroundStyle(Theme.accent)
            .padding(.vertical, ThemeSpace.compact)
            .padding(.horizontal, ThemeSpace.edge)
            .frame(minHeight: ThemeSize.hitTarget)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityRemoveTraits(.isButton)
        .accessibilityAddTraits(.isLink)
    }
}

extension BridgePersonSource {
    /// The source's name, as the page's From line gives it.
    fileprivate var name: String {
        switch self {
        case .wikipedia: "Wikipedia"
        case .discogs: "Discogs"
        case .musicBrainz: "MusicBrainz"
        }
    }
}

/// A person's bio in secondary text: four lines, then More, which shows the
/// whole of a bio that is longer.
private struct IosPersonBio: View {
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
            .overlay(alignment: .bottomTrailing) {
                if isTruncated, !isExpanded {
                    Button {
                        isExpanded = true
                    } label: {
                        Text("More")
                            .themeText(.body)
                            .foregroundStyle(Theme.accent)
                            .padding(.leading, ThemeSpace.group)
                            .background(Theme.background)
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(.top, ThemeSpace.edge)
            .padding(.horizontal, ThemeSpace.edge)
    }
}
