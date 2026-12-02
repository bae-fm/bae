import BaeKit
import SwiftUI

/// One row of a credits section under the album's tracks.
enum IosReleaseCredit: Hashable {
    /// A musician: the name, which opens their page when the library has one,
    /// over the instrument, with the tracks it covers at the end.
    case musician(name: IosDetailsLine, instrument: String, tracks: String?)
    /// A work: its title over "by" and its writers, with the tracks that
    /// perform it at the end, and `depth` levels in for a part of a work.
    case work(title: IosDetailsLine, writers: [IosDetailsLine], tracks: String?, depth: Int)
    /// A Production or Other credit: the role over the name.
    case role(role: String, name: IosDetailsLine, tracks: String?)
}

/// A heading over its credits.
struct IosReleaseCreditsSection: Hashable {
    let title: String
    let rows: [IosReleaseCredit]
}

/// A link to a site that describes the release: its name and where it goes.
struct IosReleaseLink: Hashable {
    let name: String
    let url: URL
}

/// The release's details on the album page, under its last track: the
/// release lines (`lines`) in the detail style, then the credits (`sections`)
/// one under another, each under its heading, then the release's links, as
/// the person page lists its own. Every block is the page's edge in, so the
/// lines, the headings and the pictures start where the track numbers start
/// and a credit's tracks end where the track lengths end.
struct IosReleaseDetails: View {
    private let lines: [String]
    private let sections: [IosReleaseCreditsSection]
    private let links: [IosReleaseLink]

    init(
        lines: [String],
        sections: [IosReleaseCreditsSection],
        links: [IosReleaseLink]
    ) {
        self.lines = lines
        self.sections = sections
        self.links = links
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if !lines.isEmpty {
                VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                    ForEach(Array(lines.enumerated()), id: \.offset) { _, line in
                        Text(verbatim: line)
                            .themeText(.detail)
                            .foregroundStyle(Theme.textTertiary)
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
            }
            if !links.isEmpty {
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(links, id: \.self) { IosReleaseLinkRow(link: $0) }
                }
                .padding(.top, ThemeSpace.section)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.bottom, ThemeSpace.section)
    }
}

/// One credit's row. A name or a writer that has a page opens it.
private struct IosReleaseCreditRow: View {
    let credit: IosReleaseCredit

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        switch credit {
        case .musician(let name, let instrument, let tracks):
            IosLibraryRow(
                title: name.text,
                subtitle: instrument,
                trailing: tracks,
                art: .picture(nil),
                accent: true,
                first: true,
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

    private func row<Words: View>(
        tracks: String?,
        depth: Int,
        @ViewBuilder words: () -> Words
    ) -> some View {
        HStack(spacing: ThemeSpace.group) {
            VStack(alignment: .leading, spacing: 0, content: words)
                .frame(maxWidth: .infinity, alignment: .leading)
            if let tracks {
                Text(verbatim: tracks)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textTertiary)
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

    /// The writers after "by", each in the accent and opening their page.
    private func writersLine(_ writers: [IosDetailsLine]) -> some View {
        HStack(spacing: 0) {
            Text("by ")
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            ForEach(Array(writers.enumerated()), id: \.offset) { index, writer in
                if index > 0 {
                    Text("and ")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
                name(writer, size: .detail)
            }
        }
    }

    @ViewBuilder
    private func name(_ line: IosDetailsLine, size: ThemeText = .body) -> some View {
        let words = Text(verbatim: line.text)
            .themeText(size)
            .foregroundStyle(Theme.accent)
        if let route = line.link {
            Button {
                open(route)
            } label: {
                words.contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(.isLink)
        }
        else {
            words
        }
    }
}

/// A link to a site: its mark, then its name in the accent.
private struct IosReleaseLinkRow: View {
    let link: IosReleaseLink

    @Environment(\.openURL)
    private var openURL

    var body: some View {
        Button {
            openURL(link.url)
        } label: {
            HStack(spacing: ThemeSpace.group) {
                Image(systemName: "globe")
                    .themeIcon(.medium)
                    .foregroundStyle(Theme.textSecondary)
                    .accessibilityHidden(true)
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
        .accessibilityAddTraits(.isLink)
    }
}
