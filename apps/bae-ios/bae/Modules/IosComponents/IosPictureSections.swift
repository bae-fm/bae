import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The pictures of a person in the pictures sheet: a section of the kept
/// pictures and one for each linked source that shows pictures, each
/// headed by its count, three pictures to a row. bae fetches a source's
/// pictures as the sheet opens and never stores them; a source's picture
/// the library keeps a copy of carries the Kept chip, and Discogs' data
/// notice ends the Discogs section. A source that needs a
/// key says so in its section's place, and one line under the sections
/// says which sources are still asked and which bae can't reach. A tap
/// opens a picture (`IosPictureViewer`).
public struct IosPictureSections: View {
    @CountsBody(IosPictureSections.self)
    private var countsBody

    /// The kept pictures, `nil` while the read of them has not answered.
    let kept: BridgePersonPictures?
    /// What the sources answer, read here so an answer redraws only the
    /// sections.
    let sources: AsyncSubscriptionReader<BridgePersonSourcePictures>
    let openKept: (BridgePersonPicture) -> Void
    /// Opens a source's picture, with the page its Discogs data notice opens
    /// when the source is Discogs.
    let openSource: (BridgeFetchedSource, BridgeSourcePicture, URL?) -> Void

    public init(
        kept: BridgePersonPictures?,
        sources: AsyncSubscriptionReader<BridgePersonSourcePictures>,
        openKept: @escaping (BridgePersonPicture) -> Void,
        openSource:
            @escaping (BridgeFetchedSource, BridgeSourcePicture, URL?) -> Void
    ) {
        self.kept = kept
        self.sources = sources
        self.openKept = openKept
        self.openSource = openSource
    }

    /// A picture's side.
    static var tileSize: CGFloat { 116 }

    private var columns: [GridItem] {
        Array(repeating: GridItem(.fixed(Self.tileSize), spacing: ThemeSpace.related), count: 3)
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if let kept {
                IosListHeading(Text("Kept"), count: Int(kept.count))
                grid {
                    ForEach(kept.pictures) { picture in
                        Button {
                            openKept(picture)
                        } label: {
                            PictureTile(size: Self.tileSize, isMain: picture.isMain) {
                                Artwork(picture.image.map(ImageContent.libraryImage))
                            }
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(Text("Kept in your library"))
                    }
                }
            }
            else {
                IosSpinner().padding(ThemeSpace.edge)
            }
            if let sources = sources.value {
                ForEach(sources.sections, id: \.source) { section in
                    self.section(section)
                }
                notes(sources)
            }
        }
        .padding(.bottom, ThemeSpace.section)
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    private func grid<Tiles: View>(@ViewBuilder _ tiles: () -> Tiles) -> some View {
        LazyVGrid(columns: columns, alignment: .leading, spacing: ThemeSpace.related) {
            tiles()
        }
        .padding(.horizontal, ThemeSpace.edge)
    }

    @ViewBuilder
    private func section(_ section: BridgePictureSection) -> some View {
        let name = Text(verbatim: section.source.name)
        switch section.state {
        case .needsKey:
            IosListHeading(name)
            line(Text("Needs a key"))
        case .pictures(let pictures, let count, let discogsPage):
            IosListHeading(name, count: Int(count))
            grid {
                ForEach(pictures, id: \.url) { picture in
                    Button {
                        openSource(section.source, picture, discogsPage)
                    } label: {
                        PictureTile(
                            size: Self.tileSize,
                            chip: picture.kept ? Text("Kept") : nil
                        ) {
                            IosRemotePicture(address: picture.url)
                        }
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(
                        picture.kept ? Text("Kept") : Text("From \(section.source.name), not kept")
                    )
                }
            }
            if let discogsPage {
                IosDiscogsDataNotice(page: discogsPage)
            }
        }
    }

    /// The line with a spinner for the sources still asked, which says
    /// instead that a busy MusicBrainz keeps them waiting while one does, and
    /// the line for the sources bae can't reach.
    @ViewBuilder
    private func notes(_ answer: BridgePersonSourcePictures) -> some View {
        if let asking = answer.asking {
            HStack(spacing: ThemeSpace.related) {
                IosSpinner()
                Text(verbatim: line(asking))
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(ThemeSpace.edge)
        }
        if let unreachable = answer.unreachable {
            line(
                Text("bae cannot reach \(unreachable.named()) offline, so only kept pictures show.")
            )
        }
    }

    private func line(_ asking: BridgeAskingSources) -> String {
        switch asking {
        case .named(let sources):
            String(localized: "Fetching pictures from \(sources.named(.and))…")
        case .musicBrainzBusy: .musicBrainzBusy
        }
    }

    private func line(_ words: Text) -> some View {
        words
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            // The note wraps whole where the height runs short.
            .fixedSize(horizontal: false, vertical: true)
            .padding(ThemeSpace.edge)
    }
}
