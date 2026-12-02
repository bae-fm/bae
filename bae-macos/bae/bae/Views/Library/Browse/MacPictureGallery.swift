import AppKit
import BaeKit
import SwiftUI
import UniformTypeIdentifiers

/// The person's pictures sheet: the kept pictures, then a section for each
/// linked source that offers pictures, which bae fetches as the sheet opens
/// and never stores. Beside the list the picked picture shows large with where
/// it is from and its actions: a kept picture offers Remove and Use as main, a
/// source's picture offers Keep.
struct MacPictureGallery: View {
    let artistId: String
    let onClose: () -> Void

    /// A picture the person picked: one the person keeps, or one a source
    /// shows at an address.
    enum Pick: Hashable {
        case kept(String)
        case source(BridgeFetchedSource, String)
    }

    @Environment(PersonPageReads.self)
    private var reads
    @Environment(PersonSources.self)
    private var sources
    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var reader = PersonSourcesReader()
    @State
    private var pick: Pick?

    private static var tile: CGFloat { 112 }

    /// The sheet for the person `artistId`; `pick` is the picture it starts
    /// on, for a shot.
    init(artistId: String, pick: Pick? = nil, onClose: @escaping () -> Void) {
        self.artistId = artistId
        self.onClose = onClose
        _pick = State(initialValue: pick)
    }

    var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Pictures", large: true) {
                MacButton("Add picture…", action: addPicture)
                MacButton("Done", action: onClose)
                    .keyboardShortcut(.cancelAction)
            }
            SubscriptionReader(
                id: artistId,
                subscribe: { reads.pictures(artistId) },
                content: { pictures in
                    if let pictures {
                        content(pictures.pictures)
                    }
                }
            )
        }
        .task {
            reader.open(
                artistId: artistId,
                sources: sources,
                onError: { [uiStore] in uiStore.showError($0) }
            )
        }
        .onDisappear { reader.close() }
    }

    private func content(_ kept: [BridgePersonPicture]) -> some View {
        HStack(alignment: .top, spacing: ThemeSpace.section) {
            ScrollView {
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    section(Text("Kept")) {
                        grid {
                            ForEach(kept) { picture in
                                keptTile(picture)
                            }
                        }
                    }
                    remote(kept)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            detail(kept)
                .frame(width: 320)
        }
        .padding(ThemeSpace.section)
    }

    // MARK: - Sections

    private func section<Body: View>(
        _ title: Text,
        @ViewBuilder body: () -> Body
    ) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            title.themeText(.detail).foregroundStyle(Theme.textTertiary)
            body()
        }
    }

    private func grid<Tiles: View>(
        @ViewBuilder tiles: () -> Tiles
    ) -> some View {
        LazyVGrid(
            columns: [
                GridItem(
                    .adaptive(minimum: Self.tile),
                    spacing: ThemeSpace.related
                )
            ],
            alignment: .leading,
            spacing: ThemeSpace.related
        ) { tiles() }
    }

    /// A section for each source asked: a spinner while it asks, its
    /// pictures once it answers, and one line when no source can be reached.
    @ViewBuilder
    private func remote(_ kept: [BridgePersonPicture]) -> some View {
        if let entries = reader.entries {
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
                    sourceSection(entry, kept: kept)
                }
            }
        }
        else {
            MacSpinner()
        }
    }

    @ViewBuilder
    private func sourceSection(
        _ entry: BridgeSourceEntry,
        kept: [BridgePersonPicture]
    ) -> some View {
        switch entry.state {
        case .asking:
            section(Text(verbatim: entry.source.name)) { MacSpinner() }
        case .answered(let values) where !values.pictures.isEmpty:
            section(Text(verbatim: entry.source.name)) {
                grid {
                    ForEach(values.pictures, id: \.self) { url in
                        remoteTile(entry.source, url: url, kept: kept)
                    }
                }
            }
        default:
            EmptyView()
        }
    }

    // MARK: - Tiles

    private func keptTile(_ picture: BridgePersonPicture) -> some View {
        Button {
            pick = .kept(picture.pictureId)
        } label: {
            PictureTile(image: picture.image, isMain: picture.isMain)
                .overlay {
                    if pick == .kept(picture.pictureId) {
                        Circle().strokeBorder(Theme.accent, lineWidth: 2)
                    }
                }
        }
        .buttonStyle(.plain)
    }

    private func remoteTile(
        _ source: BridgeFetchedSource,
        url: String,
        kept: [BridgePersonPicture]
    ) -> some View {
        Button {
            pick = .source(source, url)
        } label: {
            RemotePicture(address: url)
                .frame(width: Self.tile, height: Self.tile)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.cover))
                .overlay(alignment: .bottom) {
                    if kept.contains(where: { $0.originUrl == url }) {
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

    // MARK: - The picked picture

    @ViewBuilder
    private func detail(_ kept: [BridgePersonPicture]) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            switch pick {
            case .kept(let id):
                if let picture = kept.first(where: { $0.id == id }) {
                    Artwork(
                        imageRef: picture.image,
                        pointSize: 320,
                        cornerRadius: nil
                    )
                    .aspectRatio(1, contentMode: .fit)
                    Text("Kept in your library")
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                    HStack {
                        MacButton("Use as main") {
                            write { try await $0.setMainPicture($1, id) }
                        }
                        .disabled(picture.isMain)
                        MacButton("Remove") {
                            pick = nil
                            write { try await $0.removePicture($1, id) }
                        }
                        .destructive()
                    }
                }
            case .source(let source, let url):
                RemotePicture(address: url)
                    .aspectRatio(1, contentMode: .fit)
                Text("From \\(source.name), not kept")
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                MacButton("Keep") {
                    write { try await $0.keepSourcePicture($1, url) }
                }
                .disabled(kept.contains { $0.originUrl == url })
            case nil:
                EmptyView()
            }
        }
    }

    // MARK: - Writes

    private func addPicture() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.allowsMultipleSelection = false
        guard panel.runModal() == .OK, let url = panel.url else { return }
        write { writes, artistId in
            try await writes.keepPicture(artistId, try Data(contentsOf: url))
        }
    }

    private func write(
        _ body: @escaping @MainActor (PersonWrites, String) async throws -> Void
    ) {
        let (writes, artistId, uiStore) = (writes, artistId, uiStore)
        Task {
            do {
                try await body(writes, artistId)
            }
            catch {
                uiStore.showError(error)
            }
        }
    }
}

/// A picture a source shows at an address, fetched for the view and not kept.
private struct RemotePicture: View {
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
