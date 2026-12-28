import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import SwiftUI

/// The page of a work the library lacks, opened in the Library's place: its read while it
/// shows, which has bae read the work from MusicBrainz, and the page once it arrives.
public struct MacLackedWork: View {
    @CountsBody(MacLackedWork.self)
    private var countsBody

    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore

    /// The work's MusicBrainz id.
    let workKey: String

    @State
    private var page: BridgeLackedWork?
    @State
    private var error: DisplayError?
    @State
    private var reader: DetailReader<BridgeLackedWork>?

    public init(workKey: String) {
        self.workKey = workKey
    }

    public var body: some View {
        ScrollView {
            if let page {
                MacLackedWorkPage(page: page)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .collapsesLibraryHeading()
            }
        }
        .overlay {
            if let error, page == nil {
                MacNotice(error: error, look: .centered)
            }
        }
        .readOnAppear { show() }
        .onDisappear { reader?.close() }
        .countsLayout(countsBody)
    }

    private func show() {
        let reader =
            reader
            ?? DetailReader(
                open: library.workPageReads.lackedWork,
                onValue: { _, read in
                    page = read
                    error = nil
                },
                onError: { _, failure in
                    if page == nil {
                        error = DisplayError(failure)
                    }
                    else if let failure = DisplayError(failure) {
                        uiStore.showError(failure)
                    }
                }
            )
        self.reader = reader
        reader.show(workKey)
    }
}

/// The head, the people who wrote the work, the works that are its parts and its link to
/// MusicBrainz.
private struct MacLackedWorkPage: View {
    @CountsBody(MacLackedWorkPage.self)
    private var countsBody

    @Environment(\.openURL)
    private var openURL
    @Environment(UiStore.self)
    private var uiStore

    let page: BridgeLackedWork

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            head
            content
            MacSiteLinks(links: [
                MacSiteLink(
                    mark: SiteMarkKind(catalog: .musicBrainz),
                    name: bridgeCatalogName(catalog: .musicBrainz),
                    id: page.musicbrainzUrl.absoluteString,
                    open: { openURL(page.musicbrainzUrl) }
                )
            ])
            .padding(.top, ThemeSpace.group)
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var head: some View {
        Text(page.title)
            .themeText(.title)
            .lineLimit(2)
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            if case .kept(let work) = page.content, let type = work.workType {
                Text(type)
            }
            Text("Not in your library", tableName: "Person", bundle: .baeKit)
        }
        .themeText(.body)
        .foregroundStyle(Theme.textSecondary)
    }

    @ViewBuilder
    private var content: some View {
        switch page.content {
        case .fetching:
            MacSpinner(
                Text(
                    "Fetching credits and parts…",
                    tableName: "Person",
                    bundle: .baeKit
                )
            )
            .frame(maxWidth: .infinity)
            .padding(.vertical, ThemeSpace.page)
        case .unreachable:
            MacNote(
                Text(
                    "bae cannot reach \(bridgeCatalogName(catalog: .musicBrainz)), so there are no credits or parts yet.",
                    tableName: "Person",
                    bundle: .baeKit
                )
            )
        case .kept(let work):
            if !work.writers.isEmpty {
                writers(work.writers)
            }
            if !work.parts.isEmpty {
                parts(work.parts)
            }
        }
    }

    @ViewBuilder
    private func writers(_ writers: [BridgeLackedWorkWriter]) -> some View {
        MacListHeading(title: String(localized: "Credits"))
        VStack(alignment: .leading, spacing: ThemeSpace.hairline) {
            ForEach(Array(writers.enumerated()), id: \.offset) { _, writer in
                MacLibraryRowButton(
                    picture: writer.picture,
                    title: writer.name,
                    subtitle: writer.role.text,
                    bleed: true,
                    action: { uiStore.navigate(to: writer.link) }
                )
            }
        }
    }

    @ViewBuilder
    private func parts(_ parts: [BridgeLackedWorkPart]) -> some View {
        MacListHeading(title: String(localized: "Works"))
        VStack(alignment: .leading, spacing: ThemeSpace.hairline) {
            ForEach(Array(parts.enumerated()), id: \.offset) { _, part in
                MacLibraryRowButton(
                    title: part.title,
                    subtitle: part.writers,
                    bleed: true,
                    action: {
                        if let held = part.heldWorkId {
                            uiStore.openWork(held)
                        }
                        else {
                            uiStore.openLackedWork(part.workId)
                        }
                    }
                )
            }
        }
    }
}
