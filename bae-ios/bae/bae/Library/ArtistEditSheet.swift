import BaeKit
import PhotosUI
import SwiftUI
import os.log

private let logger = Logger.bae("ArtistEditSheet")

/// The Edit artist sheet: the artist's picture, which Change picture…
/// replaces from the photo library and Remove picture takes away while
/// there is one, over the artist's name. Save, off while the name is
/// blank, writes both and closes the sheet.
struct ArtistEditSheet: View {
    let artistId: String
    let picture: BridgeImageRef?

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss

    @State
    private var name: String
    @State
    private var choice = PictureChoice.kept
    @State
    private var isPickerShown = false
    /// The read of the photo the person picked last.
    @State
    private var loading: Task<Void, Never>?

    /// The side of the sheet's picture, which the board draws as a circle.
    private static var pictureSize: CGFloat { 96 }

    init(artistId: String, name: String, picture: BridgeImageRef?) {
        self.artistId = artistId
        self.picture = picture
        self._name = State(initialValue: name)
    }

    var body: some View {
        IosSheet(
            Text("Edit artist"),
            end: .action(Text("Save"), off: name.trimmingCharacters(in: .whitespaces).isEmpty) {
                save()
            }
        ) {
            ScrollView {
                VStack(spacing: ThemeSpace.related) {
                    shownPicture
                        .frame(width: Self.pictureSize, height: Self.pictureSize)
                    HStack(spacing: ThemeSpace.section) {
                        IosButton(Text("Change picture…"), kind: .plain) {
                            isPickerShown = true
                        }
                        if showsPicture {
                            IosButton(Text("Remove picture"), kind: .plain) {
                                choice = .removed
                            }
                        }
                    }
                }
                .padding(.top, ThemeSpace.section)
                .padding(.bottom, ThemeSpace.related)
                IosSection {
                    IosList {
                        IosTextField(
                            text: $name,
                            placeholder: Text(verbatim: ""),
                            title: Text("Name")
                        )
                    }
                }
            }
        }
        .photosPicker(isPresented: $isPickerShown, selection: picking, matching: .images)
        .onDisappear { loading?.cancel() }
    }

    /// The picture the sheet shows: the one the person picked, else the
    /// artist's own, else the missing picture's tile.
    @ViewBuilder
    private var shownPicture: some View {
        switch choice {
        case .picked(_, let image):
            Image(uiImage: image)
                .resizable()
                .scaledToFill()
                .clipShape(Circle())
        case .kept:
            Artwork(picture.map(ImageContent.libraryImage), round: true)
        case .removed:
            Artwork(nil, round: true)
        }
    }

    /// Whether the sheet shows a picture, which Remove picture then takes
    /// away.
    private var showsPicture: Bool {
        switch choice {
        case .picked: true
        case .kept: picture != nil
        case .removed: false
        }
    }

    /// The photo picker's selection, which holds nothing: each photo the
    /// person picks is read as they pick it, the same photo again too, and
    /// a new pick ends the read of the one before.
    private var picking: Binding<PhotosPickerItem?> {
        Binding(
            get: { nil },
            set: { item in
                guard let item else { return }
                loading?.cancel()
                loading = Task { await load(item) }
            }
        )
    }

    /// The picture the person picked; one the photo library can't hand
    /// over, or whose bytes are no image, is the person's to hear of.
    private func load(_ item: PhotosPickerItem) async {
        do {
            let bytes = try await item.loadTransferable(type: Data.self)
            guard !Task.isCancelled else { return }
            guard let bytes else {
                logger.error("The photo library handed over no data for the picked photo")
                messages.show(DisplayError(line: String(localized: "Could not read that picture.")))
                return
            }
            guard let image = UIImage(data: bytes) else {
                logger.error("The picked photo's \(bytes.count) bytes decode to no image")
                messages.show(DisplayError(line: String(localized: "Could not read that picture.")))
                return
            }
            choice = .picked(bytes, image)
        }
        catch {
            guard !Task.isCancelled else { return }
            logger.error("Could not read the picked photo: \(String(reflecting: error))")
            messages.show(
                DisplayError(
                    line: String(localized: "Could not read that picture."),
                    detail: error.localizedDescription
                )
            )
        }
    }

    private func save() {
        let (artistId, name, change) = (artistId, name, choice.change)
        let edit = library.artistWrites.edit
        messages.perform("edit artist \(artistId)") {
            try await edit(artistId, name, change)
        }
        dismiss()
    }
}

/// What the edit sheet does to the artist's picture once the person saves.
private enum PictureChoice {
    /// The picture stays as the artist has it.
    case kept
    /// The picture becomes the image the person picked: its bytes, and the
    /// image they decode to.
    case picked(Data, UIImage)
    /// The artist has no picture.
    case removed

    /// The change a save makes to the artist's picture.
    var change: BridgeArtistPictureChange {
        switch self {
        case .kept: .keep
        case .picked(let bytes, _): .replace(bytes: bytes)
        case .removed: .remove
        }
    }
}
