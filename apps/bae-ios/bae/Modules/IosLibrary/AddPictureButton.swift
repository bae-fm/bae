import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import PhotosUI
import SwiftUI
import os.log

private let logger = Logger.bae("AddPictureButton")

/// The editor's Add picture… button: it opens the system's photo picker, and
/// the photo the person picks becomes a kept picture of the person.
struct AddPictureButton: View {
    @CountsBody(AddPictureButton.self)
    private var countsBody

    let personId: String

    @State
    private var isPickerShown = false

    var body: some View {
        IosButton(Text("Add picture…"), kind: .tinted) {
            isPickerShown = true
        }
        .addsPictures(to: personId, isPickerShown: $isPickerShown)
        .countsLayout(countsBody)
    }
}

extension View {
    /// Shows the system's photo picker while `isPickerShown`, and keeps each
    /// photo the person picks as a picture of the person `personId`. A photo
    /// the photo library can't hand over is the person's to hear of; core
    /// refuses bytes that are no image.
    func addsPictures(to personId: String, isPickerShown: Binding<Bool>) -> some View {
        modifier(PictureAdding(personId: personId, isPickerShown: isPickerShown))
    }
}

private struct PictureAdding: ViewModifier {
    let personId: String
    @Binding
    var isPickerShown: Bool

    @Environment(PersonWrites.self)
    private var writes
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.commandCount)
    private var commandCount

    func body(content: Content) -> some View {
        content
            .photosPicker(isPresented: $isPickerShown, selection: picking, matching: .images)
    }

    /// The photo picker's selection, which holds nothing: each photo the
    /// person picks is read as they pick it, the same photo again too.
    private var picking: Binding<PhotosPickerItem?> {
        Binding(
            get: { nil },
            set: { item in
                guard let item else { return }
                PickedPictures.keep(
                    of: personId,
                    reading: { try await item.loadTransferable(type: Data.self) },
                    writes: writes,
                    messages: messages,
                    counting: commandCount
                )
            }
        )
    }
}

/// The photos the person picks: each is read and kept. Nothing cancels one,
/// neither the next pick nor leaving the screen.
@MainActor
enum PickedPictures {
    /// Read the photo `load` gives and keep it as a picture of the person
    /// `personId`.
    static func keep(
        of personId: String,
        reading load: @escaping @MainActor () async throws -> Data?,
        writes: PersonWrites,
        messages: SessionMessages,
        counting commandCount: UnansweredCount?
    ) {
        UnansweredCommand.task(counting: commandCount) {
            do {
                let bytes = try await load()
                guard let bytes else {
                    logger.error("The photo library handed over no data for the picked photo")
                    messages.show(
                        DisplayError(line: String(localized: "Could not read that picture."))
                    )
                    return
                }
                let keepPicture = writes.keepPicture
                messages.perform("keep a picture of person \(personId)") {
                    _ = try await keepPicture(personId, bytes)
                }
            }
            catch {
                logger.error("Could not read the picked photo: \(String(reflecting: error))")
                messages.show(
                    DisplayError(
                        line: String(localized: "Could not read that picture."),
                        detail: error.localizedDescription
                    )
                )
            }
        }
    }
}
