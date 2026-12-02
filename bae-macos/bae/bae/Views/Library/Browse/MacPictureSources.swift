import BaeKit
import SwiftUI

/// The side of a source picture's tile.
private let pictureTileSize: CGFloat = 112

/// A titled section of the pictures sheet: its name with how many pictures
/// it lists after it, over a grid of tiles.
struct PictureSection<Tiles: View>: View {
    let title: Text
    var count: UInt32?
    @ViewBuilder
    let tiles: () -> Tiles

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            HStack(spacing: ThemeSpace.inline) {
                title.themeText(.rowTitle)
                if let count {
                    Text(verbatim: "\(count)")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            LazyVGrid(
                columns: [
                    GridItem(
                        .adaptive(minimum: pictureTileSize),
                        spacing: ThemeSpace.related
                    )
                ],
                alignment: .leading,
                spacing: ThemeSpace.related
            ) { tiles() }
        }
    }
}

/// The sections of the sources the pictures sheet asked: a spinner while a
/// source asks, its pictures once it answers, and one line when no source can
/// be reached.
struct MacPictureSources: View {
    let artistId: String
    /// Each source asked; `nil` until the read delivers.
    let entries: [BridgeSourceEntry]?
    @Binding
    var pick: MacPictureGallery.Pick?

    @Environment(PersonPageReads.self)
    private var reads

    var body: some View {
        if let entries {
            if !entries.isEmpty,
                entries.allSatisfy({ $0.state == .unreachable })
            {
                Text(
                    "bae cannot reach its sources offline, so only the kept pictures show."
                )
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
            }
            else {
                ForEach(entries, id: \.source) { entry in
                    section(entry)
                }
            }
        }
        else {
            MacSpinner()
        }
    }

    @ViewBuilder
    private func section(_ entry: BridgeSourceEntry) -> some View {
        switch entry.state {
        case .asking:
            PictureSection(title: Text(verbatim: entry.source.name)) {
                MacSpinner()
            }
        case .answered(let values) where values.pictureCount > 0:
            SubscriptionReader(
                id: values.pictures,
                subscribe: {
                    reads.keptSourcePictures(artistId, values.pictures)
                },
                content: { copies in
                    PictureSection(
                        title: Text(verbatim: entry.source.name),
                        count: values.pictureCount
                    ) {
                        ForEach(
                            Array(zip(values.pictures, copies?.kept ?? [])),
                            id: \.0
                        ) { url, isKept in
                            tile(entry.source, url: url, isKept: isKept)
                        }
                    }
                }
            )
        default:
            EmptyView()
        }
    }

    private func tile(
        _ source: BridgeFetchedSource,
        url: String,
        isKept: Bool
    ) -> some View {
        Button {
            pick = .source(source, url)
        } label: {
            RemotePicture(address: url)
                .frame(width: pictureTileSize, height: pictureTileSize)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.cover))
                .overlay(alignment: .bottom) {
                    if isKept {
                        Text("Kept")
                            .themeText(.detail)
                            .foregroundStyle(Theme.onFill)
                            .padding(.horizontal, ThemeSpace.related)
                            .background(Theme.accent, in: Capsule())
                            .padding(.bottom, ThemeSpace.inline)
                    }
                }
                .overlay {
                    if pick == .source(source, url) {
                        RoundedRectangle(cornerRadius: ThemeRadius.cover)
                            .strokeBorder(Theme.accent, lineWidth: 2)
                    }
                }
        }
        .buttonStyle(.plain)
    }
}

/// A picture a source shows at an address, fetched for the view and not kept.
struct RemotePicture: View {
    let address: String

    var body: some View {
        AsyncImage(url: URL(string: address)) { phase in
            switch phase {
            case .success(let image):
                image.resizable().scaledToFill()
            case .failure:
                Rectangle().fill(Theme.surfaceElevated)
            default:
                Rectangle().fill(Theme.surfaceElevated)
                    .overlay { MacSpinner() }
            }
        }
    }
}
