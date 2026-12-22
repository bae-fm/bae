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

    /// The read of the photo the person picked last.
    @State
    private var loading: Task<Void, Never>?

    func body(content: Content) -> some View {
        content
            .photosPicker(isPresented: $isPickerShown, selection: picking, matching: .images)
            .onDisappear { loading?.cancel() }
    }

    /// The photo picker's selection, which holds nothing: each photo the
    /// person picks is read as they pick it, the same photo again too, and a
    /// new pick ends the read of the one before.
    private var picking: Binding<PhotosPickerItem?> {
        Binding(
            get: { nil },
            set: { item in
                guard let item else { return }
                loading?.cancel()
                loading = UnansweredCommand.task(counting: commandCount) {
                    await keep(item)
                }
            }
        )
    }

    private func keep(_ item: PhotosPickerItem) async {
        do {
            let bytes = try await item.loadTransferable(type: Data.self)
            guard !Task.isCancelled else { return }
            guard let bytes else {
                logger.error("The photo library handed over no data for the picked photo")
                messages.show(DisplayError(line: String(localized: "Could not read that picture.")))
                return
            }
            let (personId, keepPicture) = (personId, writes.keepPicture)
            messages.perform("keep a picture of person \(personId)") {
                _ = try await keepPicture(personId, bytes)
            }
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
}
