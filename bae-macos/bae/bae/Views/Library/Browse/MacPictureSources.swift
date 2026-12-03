import AppKit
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

/// The sections of the sources the pictures sheet asked, as core hands them
/// over: a spinner while a source asks, its pictures once it answers, and one
/// line that names the sources core could not reach.
struct MacPictureSources: View {
    let artistId: String
    /// The sections core answers; `nil` until it delivers.
    let pictures: BridgePersonSourcePictures?
    @Binding
    var pick: MacPictureGallery.Pick?

    @Environment(PersonPageReads.self)
    private var reads

    var body: some View {
        if let pictures {
            ForEach(pictures.sections, id: \.source) { section in
                self.section(section)
            }
            if !pictures.unreachable.isEmpty {
                Text(
                    verbatim: String(
                        localized:
                            "bae cannot reach \(pictures.unreachable.named) offline, so only the kept pictures show."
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

    @ViewBuilder
    private func section(_ section: BridgePictureSection) -> some View {
        let title = Text(verbatim: section.source.name)
        switch section.state {
        case .asking:
            PictureSection(title: title) { MacSpinner() }
        case .needsKey:
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                title.themeText(.rowTitle)
                Text("Needs a key")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
        case .pictures(let urls, let count):
            SubscriptionReader(
                id: urls,
                subscribe: { reads.keptSourcePictures(artistId, urls) },
                content: { copies in
                    PictureSection(title: title, count: count) {
                        ForEach(
                            Array(zip(urls, copies?.kept ?? [])),
                            id: \.0
                        ) { url, isKept in
                            tile(section.source, url: url, isKept: isKept)
                        }
                    }
                }
            )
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

extension [BridgeFetchedSource] {
    /// The sources named in one phrase, joined by "or".
    var named: String {
        map(\.name).formatted(.list(type: .or))
    }
}

/// A picture a source shows at an address, as core fetches it.
struct RemotePicture: View {
    let address: String

    @Environment(PersonSources.self)
    private var sources
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var image: NSImage?

    var body: some View {
        Group {
            if let image {
                Image(nsImage: image).resizable().scaledToFill()
            }
            else {
                Rectangle().fill(Theme.surfaceElevated)
                    .overlay { MacSpinner() }
            }
        }
        .task(id: address) {
            do {
                image = NSImage(data: try await sources.pictureBytes(address))
            }
            catch is CancellationError {
                return
            }
            catch {
                uiStore.showError(error)
            }
        }
    }
}
