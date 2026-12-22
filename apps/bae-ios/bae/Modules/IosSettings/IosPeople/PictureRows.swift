import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import PhotosUI
import SwiftUI
import os.log

private let logger = Logger.bae("PictureRows")

/// The Picture row, which opens the system's photo picker, and, while the
/// person has a picture, the Remove picture row under it. Both draw the
/// current picture and do nothing until the write of a chosen picture
/// returns. A picture the phone cannot read shows its line in an alert.
struct PictureRows: View {
    @CountsBody(PictureRows.self)
    private var countsBody

    let profile: BridgeProfile

    @Environment(Sync.self)
    private var sync
    @Environment(SessionMessages.self)
    private var messages

    @Environment(\.commandCount)
    private var commandCount
    /// The write under way, which the rows leaving the screen cancel.
    @State
    private var saving: Task<Void, Never>?

    private var isSaving: Bool { saving != nil }

    var body: some View {
        Group {
            IosRow(
                Text("Picture"),
                lead: .avatar(
                    initials: profile.initials,
                    picture: profile.avatarVersion.map { (profile.id, $0) }
                ),
                press: .picksPhoto(selection: Binding(get: { nil }, set: pick)),
                off: isSaving
            )
            .onDisappear { saving?.cancel() }
            if profile.avatarVersion != nil {
                IosRow(
                    Text("Remove picture"),
                    look: .destructive,
                    press: .runs { save { nil } },
                    off: isSaving
                )
            }
        }
        .countsLayout(countsBody)
    }

    private func pick(_ item: PhotosPickerItem?) {
        guard let item else { return }
        save {
            guard let bytes = try await item.loadTransferable(type: Data.self) else {
                throw NoPictureData()
            }
            return bytes
        }
    }

    /// Write the picture `read` returns, or clear it with none. `read` is
    /// sendable, so it runs off the main actor.
    private func save(_ read: @escaping @Sendable () async throws -> Data?) {
        saving = UnansweredCommand.task(counting: commandCount) {
            defer { saving = nil }
            let bytes: Data?
            do {
                bytes = try await read()
            }
            catch is CancellationError {
                return
            }
            catch {
                // A picked image that can't be read is the person's to hear
                // of, not a bug.
                logger.error("could not read the picked picture: \(String(reflecting: error))")
                messages.show(
                    DisplayError(
                        line: String(localized: "Could not read that picture."),
                        detail: error.localizedDescription
                    )
                )
                return
            }
            // The rows left the screen while the picture was read.
            guard !Task.isCancelled else { return }
            do {
                try await sync.setAvatar(bytes)
            }
            catch {
                logger.error("set the avatar failed: \(String(reflecting: error))")
                messages.show(error)
            }
        }
    }
}

/// The picker gave no bytes for the item the person picked.
private struct NoPictureData: Error {}
