import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import PictureGallery
import SwiftUI

/// The person's kept pictures in the editor: a round tile for each of the
/// person's own copies, the main picture with the Main chip and the accent
/// ring, then Add picture…, which opens the system's file picker. A kept
/// picture offers Use as main and Remove. A release's pictures never change.
struct MacKeptPictures: View {
    @CountsBody(MacKeptPictures.self)
    private var countsBody

    let personId: String
    let pictures: [BridgePersonPicture]
    /// Opens the sheet that browses the linked sources' pictures.
    let onBrowse: () -> Void

    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @State
    private var writer = PictureWriter()
    @Environment(\.commandCount)
    private var commandCount
    @Environment(\.filePanels)
    private var filePanels
    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        HStack(alignment: .center, spacing: ThemeSpace.fieldInset) {
            ForEach(pictures) { picture in
                PictureTile(
                    image: picture.image,
                    isMain: picture.isMain,
                    round: true
                )
                // The editor's board rings the main picture.
                .background {
                    PictureTile.selectionRing(
                        picture.isMain,
                        round: true,
                        size: PictureTile.defaultSize
                    )
                }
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
            MacButton("Add picture…") {
                writer.addPicture(
                    writes,
                    personId,
                    uiStore,
                    counting: commandCount,
                    choosing: {
                        try PictureWriter.choosePicture(
                            filePanels,
                            reportingTo: bugReports
                        )
                    }
                )
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .onDisappear { writer.cancel() }
        .countsLayout(countsBody)
    }

    private func write(
        _ body: @escaping @MainActor (PersonWrites, String) async throws -> Void
    ) {
        writer.write(
            writes,
            personId,
            uiStore,
            counting: commandCount,
            body
        )
    }
}
