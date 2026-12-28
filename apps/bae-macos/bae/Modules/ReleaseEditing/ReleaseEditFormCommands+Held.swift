import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

extension ReleaseEditFormCommands {
    /// The commands the editor sends to `form`.
    init(sendingTo form: HeldReleaseEditForm) {
        self.init(
            setField: { field, value in
                try await form.change {
                    $0.withField(field: field, value: value)
                }
            },
            changeLabels: { changes in
                try await form.change {
                    try $0.withLabelChanges(changes: changes)
                }
            },
            changeBarcodes: { changes in
                try await form.change {
                    try $0.withBarcodeChanges(changes: changes)
                }
            },
            setPressingFact: { fact in
                try await form.change { $0.withPressingFact(fact: fact) }
            },
            editAlbumPeople: { edit in
                try await form.change { $0.withAlbumPeopleEdit(edit: edit) }
            },
            changeTrack: { trackId, change in
                try await form.change {
                    try $0.withTrackChange(trackId: trackId, change: change)
                }
            },
            apply: { try await form.apply(link: $0, apply: $1) },
            applyFileTags: { try await form.applyFileTags() },
            clear: { try await form.clear() },
            unlink: { _ = try await form.change { $0.unlinked() } },
            setAlbum: { pick in
                _ = try await form.change { $0.withAlbum(pick: pick) }
            },
            setSheetPlace: { sheet, place in
                try await form.setSheetPlace(sheet, place: place)
            },
            setSheetFile: { sheetFileId, fileReference, audioFileId in
                _ = try await form.change {
                    $0.withSheetFile(
                        sheetFileId: sheetFileId,
                        fileReference: fileReference,
                        audioFileId: audioFileId
                    )
                }
            },
            facts: { await form.facts() },
            formDelivered: { try await form.parts.formDelivered() },
            cancel: { try await form.reopen() },
            save: {
                try await form.save(acceptsTrackDataLoss: $0, watched: $1)
            }
        )
    }
}
