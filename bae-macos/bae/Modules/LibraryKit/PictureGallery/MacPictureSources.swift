import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import OSLog
import SwiftUI

/// The side of a tile in the pictures sheet, kept or from a source.
let pictureTileSize: CGFloat = 112

/// A titled section of the pictures sheet: its name with how many pictures
/// it lists after it, over a grid of tiles.
struct PictureSection<Tiles: View>: View {
    @CountsBody(PictureSection.self)
    private var countsBody

    let title: Text
    var count: UInt32?
    @ViewBuilder
    let tiles: () -> Tiles

    var body: some View {
        // The board's section: the tiles 12 points under the heading, in
        // rows that keep each tile's size, 16 points apart across and 24
        // down.
        VStack(
            alignment: .leading,
            spacing: ThemeSpace.related + ThemeSpace.inline
        ) {
            MacHeadingCount(
                title: title,
                count: count.map { Text(verbatim: $0.formatted()) }
            )
            LazyVGrid(
                columns: [
                    GridItem(
                        .adaptive(
                            minimum: pictureTileSize,
                            maximum: pictureTileSize
                        ),
                        spacing: ThemeSpace.edge
                    )
                ],
                alignment: .leading,
                spacing: ThemeSpace.section
            ) { tiles() }
        }
        .countsLayout(countsBody)
    }
}

/// The sections of the sources the pictures sheet asked, as core hands them
/// over: a spinner while a source asks, its pictures once it answers, and one
/// line that names the sources core could not reach.
struct MacPictureSources: View {
    @CountsBody(MacPictureSources.self)
    private var countsBody

    /// The sections core answers, read here so an answer of one source
    /// redraws only the sections.
    let reader: AsyncSubscriptionReader<BridgePersonSourcePictures>
    @Binding
    var pick: MacPictureGallery.Pick?

    var body: some View {
        Group {
            if let pictures = reader.value {
                fetchingLine(pictures.asking)
                ForEach(pictures.sections, id: \.source) { section in
                    self.section(section)
                }
                if let unreachable = pictures.unreachable {
                    Text(
                        verbatim: String(
                            localized:
                                "bae cannot reach \(unreachable.named()) offline, so only kept pictures show."
                        )
                    )
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                }
            }
            else {
                MacSpinner()
            }
        }
        .countsLayout(countsBody)
    }

    /// One line with a spinner naming the sources still asked.
    @ViewBuilder
    private func fetchingLine(_ asking: [BridgeFetchedSource]?) -> some View {
        if let asking {
            HStack(spacing: ThemeSpace.related) {
                MacSpinner()
                Text(
                    verbatim: String(
                        localized:
                            "Fetching pictures from \(asking.named(.and))…"
                    )
                )
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
            }
        }
    }

    @ViewBuilder
    private func section(_ section: BridgePictureSection) -> some View {
        let title = Text(verbatim: section.source.name)
        switch section.state {
        case .asking:
            EmptyView()
        case .needsKey:
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                title.themeText(.rowTitle)
                Text("Needs a key")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
        case .pictures(let pictures, let count):
            PictureSection(title: title, count: count) {
                ForEach(pictures, id: \.url) { picture in
                    tile(section.source, picture)
                }
            }
        }
    }

    private func tile(
        _ source: BridgeFetchedSource,
        _ picture: BridgeSourcePicture
    ) -> some View {
        let url = picture.url
        return Button {
            pick = .source(
                MacPictureGallery.SourcePicture(source: source, url: url)
            )
        } label: {
            RemotePicture(address: url)
                .frame(width: pictureTileSize, height: pictureTileSize)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.cover))
                .overlay(alignment: .bottom) {
                    if picture.kept {
                        Text("Kept")
                            .themeText(.detail)
                            .foregroundStyle(Theme.onFill)
                            .padding(.horizontal, ThemeSpace.related)
                            .background(Theme.accent, in: Capsule())
                            .padding(.bottom, ThemeSpace.inline)
                    }
                }
                .overlay {
                    RoundedRectangle(cornerRadius: ThemeRadius.cover)
                        .strokeBorder(Theme.accent, lineWidth: 2)
                        .opacity(
                            pick
                                == .source(
                                    MacPictureGallery.SourcePicture(
                                        source: source,
                                        url: url
                                    )
                                ) ? 1 : 0
                        )
                }
        }
        .buttonStyle(.plain)
        // A source's tile is named by its source, and its Kept chip is the
        // value VoiceOver reads after it.
        .accessibilityLabel(Text(verbatim: source.name))
        .accessibilityValue(picture.kept ? Text("Kept") : Text(verbatim: ""))
    }
}

/// A picture a source shows at an address, as core fetches it.
public struct RemotePicture: View {
    @CountsBody(RemotePicture.self)
    private var countsBody

    let address: String

    public init(address: String) {
        self.address = address
    }

    @Environment(PersonSources.self)
    private var sources
    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports
    private let logger = Logger.bae("RemotePicture")
    @State
    private var image: NSImage?

    public var body: some View {
        Group {
            if let image {
                Image(nsImage: image).resizable().scaledToFill()
            }
            else {
                Rectangle().fill(Theme.surfaceElevated)
                    .overlay { MacSpinner() }
            }
        }
        .readTask(id: address) {
            do {
                let bytes = try await sources.pictureBytes(address)
                guard let decoded = NSImage(data: bytes) else {
                    uiStore.showError(
                        logger.reportBug(
                            operation: "show a source's picture",
                            detail:
                                "core gave bytes for \(address) that are no image",
                            to: bugReports
                        )
                    )
                    return
                }
                image = decoded
            }
            catch is CancellationError {
                return
            }
            catch {
                uiStore.showError(error)
            }
        }
        .countsLayout(countsBody)
    }
}
