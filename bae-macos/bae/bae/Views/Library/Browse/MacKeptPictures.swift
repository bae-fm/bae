import AppKit
import BaeKit
import SwiftUI
import UniformTypeIdentifiers

/// The person's kept pictures in the editor: a round tile for each of the
/// person's own copies, the main picture with the Main chip and the accent
/// ring, then Add picture…, which opens the system's file picker. A kept
/// picture offers Use as main and Remove. A release's pictures never change.
struct MacKeptPictures: View {
    let artistId: String
    let pictures: [BridgePersonPicture]
    /// Opens the sheet that browses the linked sources' pictures.
    let onBrowse: () -> Void

    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.group) {
            ForEach(pictures) { picture in
                PictureTile(
                    image: picture.image,
                    isMain: picture.isMain
                )
                .contextMenu {
                    if !picture.isMain {
                        Button("Use as main") {
                            write {
                                try await $0.setMainPicture(
                                    $1,
                                    picture.pictureId
                                )
                            }
                        }
                    }
                    Button("Remove") {
                        write {
                            try await $0.removePicture($1, picture.pictureId)
                        }
                    }
                }
            }
            MacButton("Browse sources…", action: onBrowse)
            MacButton("Add picture…", action: pick)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    /// Open the system's picker; the picked file joins the kept pictures.
    private func pick() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.allowsMultipleSelection = false
        guard panel.runModal() == .OK, let url = panel.url else { return }
        write { writes, artistId in
            let bytes = try Data(contentsOf: url)
            try await writes.keepPicture(artistId, bytes)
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
