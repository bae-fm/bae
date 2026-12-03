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
    private var reader = AsyncSubscriptionReader<BridgePersonSourcePictures>()
    @State
    private var pick: Pick?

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
                        content(pictures)
                    }
                }
            )
        }
        .task {
            let (sources, artistId) = (sources, artistId)
            reader.open(
                { try await sources.pictures(artistId) },
                onError: { [uiStore] in uiStore.showError($0) }
            )
        }
        .onDisappear { reader.close() }
    }

    private func content(_ kept: BridgePersonPictures) -> some View {
        HStack(alignment: .top, spacing: ThemeSpace.section) {
            ScrollView {
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    PictureSection(title: Text("Kept"), count: kept.count) {
                        ForEach(kept.pictures) { picture in
                            keptTile(picture)
                        }
                    }
                    MacPictureSources(
                        artistId: artistId,
                        pictures: reader.value,
                        pick: $pick
                    )
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            detail(kept)
                .frame(width: 320)
        }
        .padding(ThemeSpace.section)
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

    // MARK: - The picked picture

    @ViewBuilder
    private func detail(_ kept: BridgePersonPictures) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            switch pick {
            case .kept(let id):
                if let picture = kept.pictures.first(where: { $0.id == id }) {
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
                SubscriptionReader(
                    id: url,
                    subscribe: { reads.keptSourcePictures(artistId, [url]) },
                    content: { copies in
                        if copies?.kept.first ?? false {
                            MacButton("Kept") {}
                                .disabled(true)
                        }
                        else {
                            MacButton("Keep") {
                                write {
                                    try await $0.keepSourcePicture($1, url)
                                }
                            }
                        }
                    }
                )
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
