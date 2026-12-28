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
/// it lists after it, over a grid of tiles, and after them Discogs' data
/// notice when the pictures are Discogs'.
struct PictureSection<Tiles: View>: View {
    @CountsBody(PictureSection.self)
    private var countsBody

    let title: Text
    var count: UInt32?
    var discogsPage: URL?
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
            if let discogsPage {
                MacDiscogsDataNotice(page: discogsPage)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The sections of the sources the pictures sheet asked, as core hands them
/// over, then one line with a spinner that names the sources still asked, or
/// says that a busy MusicBrainz keeps them waiting, and one line that names
/// the sources core could not reach.
struct MacPictureSources: View {
    @CountsBody(MacPictureSources.self)
    private var countsBody

    /// The sections core answers, read here so an answer of one source
    /// redraws only the sections.
    let reader: AsyncSubscriptionReader<BridgePersonSourcePictures>
    @Binding
    var pick: MacPictureSections.Pick?

    var body: some View {
        Group {
            if let pictures = reader.value {
                ForEach(pictures.sections, id: \.source) { section in
                    self.section(section)
                }
                fetchingLine(pictures)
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

    /// One line with a spinner naming the sources still asked, or saying that
    /// a busy MusicBrainz keeps them waiting.
    @ViewBuilder
    private func fetchingLine(
        _ pictures: BridgePersonSourcePictures
    ) -> some View {
        if let asking = pictures.asking {
            HStack(spacing: ThemeSpace.related) {
                MacSpinner()
                Text(
                    verbatim: pictures.musicbrainzBusy
                        ? .musicBrainzBusy
                        : String(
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
        case .needsKey:
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                title.themeText(.rowTitle)
                Text("Needs a key")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
        case .pictures(let pictures, let count, let discogsPage):
            PictureSection(
                title: title,
                count: count,
                discogsPage: discogsPage
            ) {
                ForEach(pictures, id: \.url) { picture in
                    tile(section.source, picture, discogsPage)
                }
            }
        }
    }

    private func tile(
        _ source: BridgeFetchedSource,
        _ picture: BridgeSourcePicture,
        _ discogsPage: URL?
    ) -> some View {
        let url = picture.url
        let tile = MacPictureSections.Pick.source(
            MacPictureSections.SourcePicture(
                source: source,
                url: url,
                discogsPage: discogsPage
            )
        )
        let picked = pick == tile
        return ZStack {
            PictureTile.selectionRing(
                picked,
                round: false,
                size: pictureTileSize
            )
            Button {
                pick = tile
            } label: {
                RemotePicture(address: url)
                    .frame(width: pictureTileSize, height: pictureTileSize)
                    .pictureTileFace(
                        round: false,
                        chip: picture.kept ? "Kept" : nil
                    )
            }
            .buttonStyle(.plain)
            // A source's tile is named by its source, and its Kept chip is
            // the value VoiceOver reads after it.
            .accessibilityLabel(Text(verbatim: source.name))
            .accessibilityValue(
                picture.kept ? Text("Kept") : Text(verbatim: "")
            )
            .accessibilityAddTraits(picked ? .isSelected : [])
        }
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
    /// The picture that arrived, with the address it is from. It shows only
    /// while `address` names it, so no address shows another's picture.
    @State
    private var loaded: (address: String, image: NSImage)?

    public var body: some View {
        Group {
            if let loaded, loaded.address == address {
                Image(nsImage: loaded.image).resizable().scaledToFill()
            }
            else {
                Rectangle().fill(Theme.surfaceElevated)
                    .overlay { MacSpinner() }
            }
        }
        .readTask(id: address) {
            do {
                let bytes = try await sources.pictureBytes(address)
                // The bytes can arrive after `address` changed and before
                // this task hears of its cancel.
                try Task.checkCancellation()
                guard let decoded = NSImage(data: bytes) else {
                    uiStore.showError(
                        logger.reportBug(
                            operation: "show a source's picture",
                            detail: AppBug(
                                "core gave bytes that are no image",
                                localDetail: "the picture at \(address)"
                            ),
                            to: bugReports
                        )
                    )
                    return
                }
                loaded = (address, decoded)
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
