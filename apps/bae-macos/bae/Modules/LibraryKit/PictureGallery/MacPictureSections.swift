import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The person's pictures sheet: the kept pictures, then a section for each
/// linked source that offers pictures, which bae fetches as the sheet opens
/// and never stores. Beside the list the picked picture shows large with where
/// it is from and its actions: a kept picture offers Remove and Use as main, a
/// source's picture offers Keep.
public struct MacPictureSections: View {
    @CountsBody(MacPictureSections.self)
    private var countsBody

    let personId: String
    /// The person's name, which the picked picture shows under it.
    let personName: String
    let onClose: () -> Void

    /// A picture the person picked: one the person keeps, or one a source
    /// shows at an address.
    public enum Pick: Hashable {
        case kept(pictureId: String)
        case source(SourcePicture)
    }

    /// A picture a source shows: the source and its address.
    public struct SourcePicture: Hashable {
        let source: BridgeFetchedSource
        let url: String
    }

    @Environment(PersonEditorReads.self)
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
    /// The picture the person added with Add picture…, which carries a chip.
    @State
    private var added: String?
    @State
    private var writer = PictureWriter()
    @Environment(\.filePanels)
    private var filePanels

    /// The sheet for the person `personId`; `pick` is the picture it starts
    /// on, for a shot.
    public init(
        personId: String,
        personName: String,
        pick: Pick? = nil,
        added: String? = nil,
        onClose: @escaping () -> Void
    ) {
        self.personId = personId
        self.personName = personName
        self.onClose = onClose
        _pick = State(initialValue: pick)
        _added = State(initialValue: added)
    }

    public var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Pictures", large: true) {
                MacButton("Add picture…") {
                    writer.addPicture(filePanels, writes, personId, uiStore) {
                        added = $0
                    }
                }
                MacButton("Done", action: onClose)
                    .keyboardShortcut(.cancelAction)
            }
            SubscriptionReader(
                id: personId,
                subscribe: { reads.pictures(personId) },
                content: { pictures in
                    if let pictures {
                        content(pictures)
                    }
                }
            )
        }
        .readTask {
            let (sources, personId) = (sources, personId)
            reader.open(
                { try await sources.pictures(personId) },
                onError: { [uiStore] in uiStore.showError($0) }
            )
        }
        .onDisappear {
            reader.close()
            writer.cancel()
        }
        // The sheet aligns nothing by a guide of its views.
        .stoppingAlignmentQuestions()
        .countsLayout(countsBody)
    }

    private func content(_ kept: BridgePersonPictures) -> some View {
        HStack(alignment: .top, spacing: 0) {
            ScrollView {
                VStack(alignment: .leading, spacing: ThemeSpace.section) {
                    PictureSection(title: Text("Kept"), count: kept.count) {
                        ForEach(kept.pictures) { picture in
                            keptTile(picture)
                        }
                    }
                    MacPictureSources(
                        reader: reader,
                        pick: $pick
                    )
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                // Room for a selected tile's ring, which the scroll view
                // would clip, with the tiles where they were.
                .padding(PictureTile.ring)
            }
            .padding(-PictureTile.ring)
            .padding(ThemeSpace.section)
            MacDivider(axis: .vertical)
            // The picked picture's panel: a well the height of the sheet's
            // body, as the board draws it.
            detail
                .frame(width: 400)
                .frame(maxHeight: .infinity, alignment: .top)
                .padding(ThemeSpace.section)
                .background(Theme.well)
        }
    }

    private static let detailSize: CGFloat = 300

    /// The sheet's size on a window of size `window`: its own, kept inside the
    /// window.
    public nonisolated static func sheetSize(in window: CGSize) -> CGSize {
        CGSize(
            width: min(1100, window.width),
            height: min(760, window.height)
        )
    }

    // MARK: - Tiles

    private func keptTile(_ picture: BridgePersonPicture) -> some View {
        ZStack {
            PictureTile.selectionRing(
                pick == Pick.kept(pictureId: picture.pictureId),
                round: false,
                size: pictureTileSize
            )
            keptTileButton(picture)
        }
    }

    private func keptTileButton(_ picture: BridgePersonPicture) -> some View {
        Button {
            pick = .kept(pictureId: picture.pictureId)
        } label: {
            PictureTile(
                image: picture.image,
                isMain: picture.isMain,
                size: pictureTileSize,
                chip: keptChip(picture)
            )
        }
        .buttonStyle(.plain)
        // The sheet names a kept picture by where it is kept, and its chip
        // is the value VoiceOver reads after it.
        .accessibilityLabel(Text("Kept in your library"))
        .accessibilityValue(
            PictureTile.chipLabel(
                isMain: picture.isMain,
                chip: keptChip(picture)
            )
            .map { Text($0) } ?? Text(verbatim: "")
        )
    }

    /// The chip an added picture carries, which the picture sheet's tile and
    /// its VoiceOver value both read.
    private func keptChip(_ picture: BridgePersonPicture) -> LocalizedStringKey?
    {
        added == picture.pictureId ? "From this Mac" : nil
    }

    // MARK: - The picked picture

    @ViewBuilder
    private var detail: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            switch pick {
            case .kept(let pictureId):
                SubscriptionReader(
                    id: pictureId,
                    subscribe: { reads.picture(personId, pictureId) },
                    keepsLast: true,
                    content: { answer in
                        if let picture = answer?.value {
                            keptDetail(picture)
                        }
                    }
                )
            case .source(let picked):
                // The last pick stays, with its own flag, until the new pick's
                // flag answers.
                SubscriptionReader(
                    id: picked,
                    subscribe: {
                        reads.sourcePictureKept(personId, picked.url)
                    },
                    keepsLast: true,
                    content: { answer in
                        if let answer {
                            sourceDetail(
                                answer.id.source,
                                url: answer.id.url,
                                kept: answer.value
                            )
                        }
                    }
                )
            case nil:
                EmptyView()
            }
        }
    }

    private func sourceDetail(
        _ source: BridgeFetchedSource,
        url: String,
        kept: Bool
    ) -> some View {
        pickedPicture(
            RemotePicture(address: url),
            from: Text("From \(source.name), not kept")
        ) {
            if kept {
                MacButton("Kept", kind: .primary) {}
                    .disabled(true)
            }
            else {
                MacButton("Keep", kind: .primary) {
                    write { try await $0.keepSourcePicture($1, url) }
                }
            }
        }
    }

    private func keptDetail(_ picture: BridgePersonPicture) -> some View {
        pickedPicture(
            Artwork(
                imageRef: picture.image,
                pointSize: Self.detailSize,
                cornerRadius: nil
            ),
            from: Text("Kept in your library")
        ) {
            MacButton("Remove") {
                pick = nil
                write { try await $0.removePicture($1, picture.pictureId) }
            }
            MacButton("Use as main", kind: .primary) {
                write { try await $0.setMainPicture($1, picture.pictureId) }
            }
            .disabled(picture.isMain)
        }
    }

    /// The picked picture large, under it the person's name and where the
    /// picture is from, then its actions.
    private func pickedPicture(
        _ picture: some View,
        from source: Text,
        @ViewBuilder actions: () -> some View
    ) -> some View {
        VStack(alignment: .center, spacing: ThemeSpace.compact) {
            picture
                .frame(width: Self.detailSize, height: Self.detailSize)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.cover))
            Text(verbatim: personName)
                .themeText(.heading)
            source
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            HStack(spacing: ThemeSpace.related) { actions() }
                .padding(.top, ThemeSpace.group)
        }
    }

    // MARK: - Writes

    private func write(
        _ body: @escaping @MainActor (PersonWrites, String) async throws -> Void
    ) {
        writer.write(writes, personId, uiStore, body)
    }
}
