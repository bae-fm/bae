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
/// returns. The write runs on after the rows leave the screen. A picture the
/// phone cannot read, or a write that fails, shows its line in an alert.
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
    /// Whether a write these rows asked for is under way.
    @State
    private var isSaving = false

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
    /// sendable, so it runs off the main actor. Core does not keep the order
    /// of two picture writes, so they run one at a time.
    private func save(_ read: @escaping @Sendable () async throws -> Data?) {
        isSaving = true
        let sync = sync
        let messages = messages
        sync.pictureWrites.enqueue(counting: commandCount) {
            defer { isSaving = false }
            let bytes: Data?
            do {
                bytes = try await read()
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
            do {
                try await sync.setAvatar(bytes)
            }
            catch {
                if let failure = logger.failure("set the avatar failed", error) {
                    messages.show(failure)
                }
            }
        }
    }
}

/// The picker gave no bytes for the item the person picked.
private struct NoPictureData: Error {}
