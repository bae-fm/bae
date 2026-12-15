import BaeKit
import BaeKitViews
import SwiftUI

/// The release identity shown throughout import: title, artist, the edition
/// and copy lines, and the source-audio facts observed by the scan.
public struct ImportReleaseSummary {
    public let title: String
    let titleIsPlaceholder: Bool
    let artist: String?
    /// The edition and copy lines, when the summary states pressing details.
    let pressing: PressingLines?
    let sourceAudio: BridgeSourceAudioSummary?

    struct PressingLines {
        let edition: String
        let copy: String

        init(_ lines: BridgeDraftReleaseLines) {
            edition = PressingText.line(lines.editionTerms)
            copy = PressingText.copyLine(
                media: lines.mediaTerms,
                details: lines.pressingDetails,
                length: lines.totalDuration
            )
        }
    }

    /// The candidate's draft, from its `summary`, with the folder's audio.
    public init(summary: BridgeCandidateDraftSummary) {
        let values = summary.metadataDraft
        titleIsPlaceholder = values.albumTitle.isEmpty
        title =
            values.albumTitle.isEmpty
            ? Self.placeholderTitle : values.albumTitle
        artist =
            values.albumPersonAssignments.isEmpty
            ? nil
            : bridgeCreditLine(credits: values.albumPersonAssignments).text
        pressing = summary.releaseLines.map(PressingLines.init)
        sourceAudio = summary.sourceAudio
    }

    /// The album a list row's reading names.
    public init(album: BridgeAlbumLine) {
        if let albumTitle = album.title {
            titleIsPlaceholder = false
            title = albumTitle
        }
        else {
            titleIsPlaceholder = true
            title = Self.placeholderTitle
        }
        artist = album.artistLine?.text
        pressing = nil
        sourceAudio = nil
    }

    /// A folder that failed validation, as its tags call the release: the
    /// album title, and the artist under it.
    public init(tags: BridgeSkippedTags) {
        titleIsPlaceholder = false
        title = tags.albumTitle
        artist = tags.artist?.text
        pressing = nil
        sourceAudio = nil
    }

    /// The title shown in place of a release's empty album title.
    private static var placeholderTitle: String {
        String(localized: "Album title")
    }
}

/// An import release summary, scaled for the sidebar or the card, with the
/// caller's accessory after the title.
public struct MacImportReleaseSummary<TitleAccessory: View>: View {
    @CountsBody(MacImportReleaseSummary.self)
    private var countsBody

    public enum Style {
        case sidebar
        case card
    }

    let summary: ImportReleaseSummary
    let style: Style
    @ViewBuilder
    let titleAccessory: () -> TitleAccessory

    public init(
        summary: ImportReleaseSummary,
        style: Style,
        @ViewBuilder titleAccessory: @escaping () -> TitleAccessory
    ) {
        self.summary = summary
        self.style = style
        self.titleAccessory = titleAccessory
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            titleLine
            artistLine
            if style.showsFacts, let pressing = summary.pressing {
                factLine(pressing.edition)
                    .padding(.top, style.factsTopPadding)
                factLine(pressing.copy)
            }
            if style.showsFacts, let sourceAudio = summary.sourceAudio {
                SourceAudioLine(sourceAudio: sourceAudio)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    /// The title and the caller's accessory; the title truncates first.
    private var titleLine: some View {
        HStack(spacing: ThemeSpace.compact) {
            Text(summary.title)
                .themeText(style.titleText)
                .foregroundStyle(
                    summary.titleIsPlaceholder
                        ? Theme.textSecondary : Theme.textPrimary
                )
                .cutLine(.prose)
            titleAccessory()
                .layoutPriority(1)
        }
    }

    @ViewBuilder
    private func factLine(_ line: String) -> some View {
        if !line.isEmpty {
            Text(line)
                .themeText(.detail)
                .foregroundStyle(Theme.textTertiary)
                .lineLimit(1)
        }
    }

    @ViewBuilder
    private var artistLine: some View {
        if let artist = summary.artist {
            Text(artist)
                .themeText(style.artistText)
                .foregroundStyle(Theme.textSecondary)
                .cutLine(.prose)
        }
    }
}

extension MacImportReleaseSummary where TitleAccessory == EmptyView {
    public init(summary: ImportReleaseSummary, style: Style) {
        self.init(summary: summary, style: style) { EmptyView() }
    }
}

extension MacImportReleaseSummary.Style {
    fileprivate var titleText: ThemeText {
        switch self {
        case .sidebar: .rowTitle
        case .card: .heading
        }
    }

    fileprivate var artistText: ThemeText {
        switch self {
        case .sidebar: .detail
        case .card: .body
        }
    }

    fileprivate var factsTopPadding: CGFloat {
        switch self {
        case .sidebar: ThemeSpace.hairline
        case .card: ThemeSpace.inline
        }
    }

    fileprivate var showsFacts: Bool {
        switch self {
        case .sidebar: false
        case .card: true
        }
    }
}

/// The audio the scan read, as one line: the format, or the facts the files
/// disagree on.
struct SourceAudioLine: View {
    @CountsBody(SourceAudioLine.self)
    private var countsBody

    let sourceAudio: BridgeSourceAudioSummary

    var body: some View {
        Text(sourceAudio.text)
            .themeText(.detail)
            .foregroundStyle(Theme.textTertiary)
            .multilineTextAlignment(.leading)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
            .accessibilityLabel(localizedCoreString("core.audio.label"))
            .accessibilityValue(sourceAudio.spokenText)
            .countsLayout(countsBody)
    }
}
