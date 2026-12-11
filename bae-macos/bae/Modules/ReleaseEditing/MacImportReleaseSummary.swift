import BaeKit
import BaeKitViews
import SwiftUI

/// The release identity shown throughout import: title, artist, the edition
/// and copy lines, and the source-audio facts observed by the scan.
public struct ImportReleaseSummary {
    public let title: String
    let titleIsPlaceholder: Bool
    let artist: String?
    /// What the release prints: its year, each label with its catalog
    /// numbers, then its country; empty for a draft from the files' own tags.
    let editionLine: String
    /// What the person has: the media and details, then the length; empty
    /// for a draft from the files' own tags.
    let copyLine: String
    let sourceAudio: BridgeSourceAudioSummary?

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
        let lines = summary.releaseLines
        editionLine =
            lines.map { PressingText.line($0.editionTerms) } ?? ""
        copyLine =
            lines.map {
                PressingText.copyLine(
                    media: $0.mediaTerms,
                    details: $0.pressingDetails,
                    length: $0.totalDuration
                )
            } ?? ""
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
        editionLine = ""
        copyLine = ""
        sourceAudio = nil
    }

    /// A folder that failed validation, as its tags call the release: the
    /// album title, and the artist under it.
    public init(tags: BridgeSkippedTags) {
        titleIsPlaceholder = false
        title = tags.albumTitle
        artist = tags.artist?.text
        editionLine = ""
        copyLine = ""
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
            if style.showsFacts {
                factLine(summary.editionLine)
                    .padding(.top, style.factsTopPadding)
                factLine(summary.copyLine)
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
