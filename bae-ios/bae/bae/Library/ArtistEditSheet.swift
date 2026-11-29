import BaeKit
import PhotosUI
import SwiftUI

/// The Edit artist sheet: the artist's picture, which Change picture…
/// replaces from the photo library and Remove picture takes away while
/// there is one, over the artist's name. Save, off while the name is
/// blank, writes both and closes the sheet.
struct ArtistEditSheet: View {
    let artist: BridgeArtistSummary

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss

    @State
    private var name: String
    @State
    private var picture = PictureChoice.kept
    @State
    private var isPickerShown = false
    @State
    private var pickedItem: PhotosPickerItem?

    /// The side of the sheet's picture, which the board draws as a circle.
    private static var pictureSize: CGFloat { 96 }

    init(artist: BridgeArtistSummary) {
        self.artist = artist
        self._name = State(initialValue: artist.name)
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
                                picture = .removed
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
        .photosPicker(isPresented: $isPickerShown, selection: $pickedItem, matching: .images)
        .task(id: pickedItem) { await load(pickedItem) }
    }

    /// The picture the sheet shows: the one the person picked, else the
    /// artist's own, else the missing picture's tile.
    @ViewBuilder
    private var shownPicture: some View {
        switch picture {
        case .picked(_, let image):
            Image(uiImage: image)
                .resizable()
                .scaledToFill()
                .clipShape(Circle())
        case .kept:
            Artwork(artist.image.map(ImageContent.libraryImage), round: true)
        case .removed:
            Artwork(nil, round: true)
        }
    }

    /// Whether the sheet shows a picture, which Remove picture then takes
    /// away.
    private var showsPicture: Bool {
        switch picture {
        case .picked: true
        case .kept: artist.image != nil
        case .removed: false
        }
    }

    /// The picture the person picked; one the photo library can't hand
    /// over, or whose bytes are no image, is the person's to hear of. The
    /// selection clears once read, so picking the same photo again reads it
    /// again.
    private func load(_ item: PhotosPickerItem?) async {
        guard let item else { return }
        defer { pickedItem = nil }
        do {
            guard let bytes = try await item.loadTransferable(type: Data.self),
                let image = UIImage(data: bytes)
            else {
                messages.show(DisplayError(line: String(localized: "Could not read that picture.")))
                return
            }
            picture = .picked(bytes, image)
        }
        catch {
            messages.show(
                DisplayError(
                    line: String(localized: "Could not read that picture."),
                    detail: error.localizedDescription
                )
            )
        }
    }

    private func save() {
        let (artistId, name, change) = (artist.artistId, name, picture.change)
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
