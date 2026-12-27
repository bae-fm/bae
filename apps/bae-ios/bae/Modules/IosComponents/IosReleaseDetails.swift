import BaeKit
import BaeKitServices
import BaeKitViews
import IosServices
import SwiftUI

/// One row of a credits section under the album's tracks.
public enum IosReleaseCredit: Hashable {
    /// A musician: their picture and the name, which opens their page when
    /// the library has one, over the instrument, with the tracks it covers at
    /// the end.
    case musician(
        name: IosDetailsLine,
        picture: ImageContent?,
        instrument: String,
        tracks: String?
    )
    /// A work: its title over "by" and its writers as one sentence, with the tracks that
    /// perform it at the end, and `depth` levels in for a part of a work.
    case work(title: IosDetailsLine, writers: [BridgeNameLink], tracks: String?, depth: Int)
    /// A Production or Other credit: the role over the name.
    case role(role: String, name: IosDetailsLine, tracks: String?)
}

/// A heading over its credits.
public struct IosReleaseCreditsSection: Hashable {
    let title: String
    let rows: [IosReleaseCredit]

    public init(
        title: String,
        rows: [IosReleaseCredit]
    ) {
        self.title = title
        self.rows = rows
    }
}

/// A link to a site that describes the release: its name, the mark of its
/// site and where it goes.
public struct IosReleaseLink: Hashable {
    let name: String
    let site: BridgeLinkSite
    let url: URL

    public init(
        name: String,
        site: BridgeLinkSite,
        url: URL
    ) {
        self.name = name
        self.site = site
        self.url = url
    }
}

/// The release's details on the album page, under its last track: the
/// release lines (`lines`) in the detail style, then the credits (`sections`)
/// one under another, each under its heading, then the release's links, as
/// the person page lists its own, and last the Discogs data notice when the
/// release shows data from Discogs (`discogsPage`). Every block is the page's edge in, so the
/// lines, the headings and the pictures start where the track numbers start
/// and a credit's tracks end where the track lengths end.
public struct IosReleaseDetails: View {
    @CountsBody(IosReleaseDetails.self)
    private var countsBody

    private let lines: [String]
    private let sections: [IosReleaseCreditsSection]
    private let links: [IosReleaseLink]
    private let discogsPage: URL?

    public init(
        lines: [String],
        sections: [IosReleaseCreditsSection],
        links: [IosReleaseLink],
        discogsPage: URL?
    ) {
        self.lines = lines
        self.sections = sections
        self.links = links
        self.discogsPage = discogsPage
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if !lines.isEmpty {
                VStack(alignment: .leading, spacing: ThemeSpace.line) {
                    ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                        Text(verbatim: line)
                            .themeText(.detail)
                            .foregroundStyle(Theme.textSecondary)
                    }
                }
                .padding(.top, ThemeSpace.section)
                .padding(.horizontal, ThemeSpace.edge)
            }
            ForEach(Array(sections.enumerated()), id: \.offset) { _, section in
                VStack(alignment: .leading, spacing: 0) {
                    IosListHeading(Text(verbatim: section.title))
                    ForEach(Array(section.rows.enumerated()), id: \.offset) { _, credit in
                        IosReleaseCreditRow(credit: credit)
                    }
                }
                .accessibilityElement(children: .contain)
                .accessibilityLabel(Text(verbatim: section.title))
            }
            if !links.isEmpty {
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(links, id: \.self) { IosReleaseLinkRow(link: $0) }
                }
                .padding(.top, ThemeSpace.section)
                .accessibilityElement(children: .contain)
                .accessibilityLabel(Text("Links"))
            }
            if let discogsPage {
                IosDiscogsDataNotice(page: discogsPage)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.bottom, ThemeSpace.section)
        .countsLayout(countsBody)
    }
}

/// One credit's row. A name or a writer that has a page opens it.
private struct IosReleaseCreditRow: View {
    @CountsBody(IosReleaseCreditRow.self)
    private var countsBody

    let credit: IosReleaseCredit

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        Group {
            switch credit {
            case .musician(let name, let picture, let instrument, let tracks):
                IosLibraryRow(
                    title: name.text,
                    subtitle: instrument,
                    trailing: tracks,
                    art: .picture(picture),
                    accent: true,
                    action: name.link.map { route in { open(route) } }
                )
            case .work(let title, let writers, let tracks, let depth):
                row(tracks: tracks, depth: depth) {
                    name(title)
                    if !writers.isEmpty {
                        writersLine(writers)
                    }
                }
            case .role(let role, let person, let tracks):
                row(tracks: tracks, depth: 0) {
                    Text(verbatim: role)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                    name(person)
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func row<Words: View>(
        tracks: String?,
        depth: Int,
        @ViewBuilder words: () -> Words
    ) -> some View {
        HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: 0, content: words)
                // VoiceOver reads the row's words together, then the track
                // numbers beside them.
                .accessibilityElement(children: .contain)
                .frame(maxWidth: .infinity, alignment: .leading)
            if let tracks {
                Text(verbatim: tracks)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .padding(.vertical, ThemeSpace.compact)
        .padding(.leading, ThemeSpace.edge + partIndent(depth))
        .padding(.trailing, ThemeSpace.edge)
        .accessibilityElement(children: .contain)
    }

    /// How far in a work's parts start: where the track titles start.
    private func partIndent(_ depth: Int) -> CGFloat {
        CGFloat(depth) * (ThemeSize.lead + ThemeSpace.related)
    }

    /// "by" and the writers as one sentence, each writer that has a page a
    /// link in the accent.
    private func writersLine(_ writers: [BridgeNameLink]) -> some View {
        LinkedNamesText(
            people: writers,
            lead: String(localized: "by"),
            text: .detail,
            linkColor: Theme.accent,
            wordColor: Theme.textSecondary
        ) { open($0.route) }
    }

    private func name(_ line: IosDetailsLine, text: ThemeText = .body) -> some View {
        IosDetailsLineView(line: line, text: text, color: Theme.accent)
    }
}

/// A link to a site: its mark, then its name in the accent.
private struct IosReleaseLinkRow: View {
    @CountsBody(IosReleaseLinkRow.self)
    private var countsBody

    let link: IosReleaseLink

    @Environment(\.openURL)
    private var openURL

    var body: some View {
        Button {
            openURL(link.url)
        } label: {
            HStack(spacing: ThemeSpace.group) {
                SiteMark(link.site)
                Text(verbatim: link.name)
                    .themeText(.body)
                    .foregroundStyle(Theme.accent)
                Spacer(minLength: 0)
            }
            .padding(.vertical, ThemeSpace.compact)
            .padding(.horizontal, ThemeSpace.edge)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityRemoveTraits(.isButton)
        .accessibilityAddTraits(.isLink)
        .countsLayout(countsBody)
    }
}
