#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore

    /// The release editor's initial form and the snapshots a test supplies after edits.
    public final class FakeReleaseEditing: BridgeEditing, @unchecked Sendable {
        public let line: OwedAnswers
        private let releaseId: String
        private let opening: FakeReleaseEditSnapshot
        private let change: FakeReleaseEditForm.Change
        private let save: Save?
        private let fileTagsFailure: BridgeError?
        /// What the first opening of the editor fails with, until it has.
        private let openFailure: Recorded<BridgeError?>
        private let headReads = CallLog<FakeReleaseEditHeadRead>()
        private let trackReads = CallLog<FakeReleaseEditTracksRead>()
        private let applyStepReads = CallLog<FakeCatalogApplyStepRead>()
        private let saveWaitReads = CallLog<FakeReleaseSaveWaitRead>()

        public typealias Save =
            @Sendable (FakeReleaseEditSnapshot, Bool) throws -> (
                albumId: String, form: FakeReleaseEditSnapshot
            )

        public init(
            line: OwedAnswers,
            releaseId: String,
            opening: FakeReleaseEditSnapshot,
            change: @escaping FakeReleaseEditForm.Change,
            save: Save? = nil,
            fileTagsFailure: BridgeError? = nil,
            openFailure: BridgeError? = nil
        ) {
            self.line = line
            self.releaseId = releaseId
            self.opening = opening
            self.change = change
            self.save = save
            self.fileTagsFailure = fileTagsFailure
            self.openFailure = Recorded(openFailure)
            super.init(noHandle: BridgeEditing.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake editing area needs a test form.")
        }

        public override func openReleaseEdit(releaseId: String) async throws
            -> BridgeReleaseEditForm
        {
            try await line.cancellableCall("openReleaseEdit", releaseId) {
                guard releaseId == self.releaseId else {
                    throw line.fail(
                        "The test gave no editor for release \(releaseId)."
                    )
                }
                let failure = openFailure.change { stored in
                    defer { stored = nil }
                    return stored
                }
                if let failure { throw failure }
                return FakeReleaseEditForm(
                    line: line,
                    releaseId: releaseId,
                    snapshot: opening,
                    isOpening: true,
                    change: change
                )
            }
        }

        public override func saveReleaseEdit(
            form: BridgeReleaseEditForm,
            acceptsTrackDataLoss: Bool,
            save watched: BridgeReleaseSave?
        ) async throws -> BridgeReleaseEditSaved {
            guard let form = form as? FakeReleaseEditForm, let save else {
                throw line.fail("The test gave no release edit save answer.")
            }
            let arguments =
                "\(form.releaseId()), \(acceptsTrackDataLoss), \(form.edit()), "
                + "\(String(describing: form.snapshot.albumArtists))"
            return try await line.cancellableWrite("saveReleaseEdit", arguments)
            {
                if (watched as? FakeReleaseSave)?.isStopped == true {
                    throw BridgeError.Cancelled
                }
                let saved = try save(form.snapshot, acceptsTrackDataLoss)
                return BridgeReleaseEditSaved(
                    albumId: saved.albumId,
                    form: FakeReleaseEditForm(
                        line: line,
                        releaseId: releaseId,
                        snapshot: saved.form,
                        change: change
                    )
                )
            }
        }

        public override func releaseSave() -> BridgeReleaseSave {
            line.record("releaseSave")
            return FakeReleaseSave(line: line)
        }

        public override func subscribeReleaseSaveWait(save: BridgeReleaseSave)
            -> ReleaseSaveWaitSubscription
        {
            line.record("subscribeReleaseSaveWait")
            let read = FakeReleaseSaveWaitRead(line: line)
            saveWaitReads.record(read)
            return read
        }

        /// The reads of each save's wait owe `waits`.
        public func owe(saveWaits waits: Bool) {
            for read in saveWaitReads.all { read.owe(waits) }
        }

        public override func applyReleaseEditFileTags(
            form: BridgeReleaseEditForm
        ) async throws -> BridgeReleaseEditForm {
            try await replace(
                form,
                calling: "applyReleaseEditFileTags",
                with: .fileTags,
                failure: fileTagsFailure
            )
        }

        public override func applyReleaseEditCatalog(
            form: BridgeReleaseEditForm,
            link: BridgePressingLink,
            apply: BridgeCatalogApply?
        ) async throws -> BridgeReleaseEditForm {
            line.record("releaseEdit.catalogLink", "\(link)")
            return try await replace(
                form,
                calling: "applyReleaseEditCatalog",
                with: .catalog(link)
            )
        }

        public override func catalogApply() -> BridgeCatalogApply {
            line.record("catalogApply")
            return FakeCatalogApply()
        }

        public override func subscribeCatalogApplyStep(
            apply: BridgeCatalogApply
        ) -> CatalogApplyStepSubscription {
            line.record("subscribeCatalogApplyStep")
            let read = FakeCatalogApplyStepRead(line: line)
            applyStepReads.record(read)
            return read
        }

        /// The reads of each apply's step owe `step`.
        public func owe(applyStep step: BridgeCatalogApplyStep?) {
            for read in applyStepReads.all { read.owe(step) }
        }

        public override func clearReleaseEdit(form: BridgeReleaseEditForm)
            async throws -> BridgeReleaseEditForm
        {
            try await replace(form, calling: "clearReleaseEdit", with: .clear)
        }

        private func replace(
            _ form: BridgeReleaseEditForm,
            calling name: String,
            with edit: FakeReleaseEditForm.Edit,
            failure: BridgeError? = nil
        ) async throws -> BridgeReleaseEditForm {
            guard let form = form as? FakeReleaseEditForm else {
                throw line.fail("The test gave no fake form for \(name).")
            }
            // The app cancels these calls when the editor closes.
            return try await line.cancellableCall(
                name,
                "\(form.releaseId()), \(form.edit())"
            ) {
                if let failure { throw failure }
                return FakeReleaseEditForm(
                    line: line,
                    releaseId: releaseId,
                    snapshot: try change(form.snapshot, edit),
                    change: change
                )
            }
        }

        public override func subscribeReleaseEditHead()
            -> ReleaseEditHeadSubscription
        {
            line.record("subscribeReleaseEditHead")
            let read = FakeReleaseEditHeadRead(line: line)
            headReads.record(read)
            return read
        }

        public func publishHead(_ head: BridgeReleaseEditHead) {
            for read in headReads.all { read.publish(head) }
        }

        public override func subscribeReleaseEditAlbumArtists()
            -> ReleaseEditAlbumArtistsSubscription
        {
            line.record("subscribeReleaseEditAlbumArtists")
            return FakeReleaseEditAlbumArtistsRead(line: line)
        }

        public override func subscribeReleaseEditTracks()
            -> ReleaseEditTracksSubscription
        {
            line.record("subscribeReleaseEditTracks")
            let read = FakeReleaseEditTracksRead(line: line)
            trackReads.record(read)
            return read
        }

        public func publishTracks(_ tracks: [BridgeTrackTableSide]?) {
            for read in trackReads.all { read.publish(tracks) }
        }

        public override func subscribeReleaseEditFiles()
            -> ReleaseEditFilesSubscription
        {
            line.record("subscribeReleaseEditFiles")
            return FakeReleaseEditFilesRead(line: line)
        }

        public override func subscribeReleaseEditImages()
            -> ReleaseEditImagesSubscription
        {
            line.record("subscribeReleaseEditImages")
            return FakeReleaseEditImagesRead(line: line)
        }

        public override func subscribeReleaseEditFiledAlbum()
            -> ReleaseEditFiledAlbumSubscription
        {
            line.record("subscribeReleaseEditFiledAlbum")
            return FakeReleaseEditFiledAlbumRead(line: line)
        }

        public override func subscribeReleaseEditFilesToRead()
            -> ReleaseEditFilesToReadSubscription
        {
            line.record("subscribeReleaseEditFilesToRead")
            return FakeReleaseEditFilesToReadRead(line: line)
        }

    }

    public struct FakeReleaseEditSnapshot: Sendable {
        public enum Part: Hashable, Sendable {
            case head, albumArtists, tracks, files, images, filedAlbum,
                filesToRead
        }

        public var values: BridgeRawReleaseEdit
        public var pressingOffers: BridgePressingOffers
        public var changed = false
        public var invalid: BridgeValidationReason?
        public var head: BridgeReleaseEditHead?
        public var albumArtists: BridgeArtistField?
        public var tracks: [BridgeTrackTableSide]?
        public var files: [BridgeMappingFileRow]?
        public var images: [BridgeReleaseImage]?
        public var filedAlbum: BridgeDraftAlbum?
        public var filesToRead: [String]?
        /// The live reads that owe a new value when a command returns this form.
        public var changedParts: Set<Part> = []
        /// What a read throws when the editor points it at this form, as core
        /// does when it cannot move the read.
        public var readFailure: BridgeError?
        /// What the wait for the screen to take a part of this form fails
        /// with.
        public var deliveryFailures: [Part: BridgeError] = [:]

        public init(
            values: BridgeRawReleaseEdit,
            pressingOffers: BridgePressingOffers
        ) {
            self.values = values
            self.pressingOffers = pressingOffers
        }
    }

    public final class FakeReleaseEditForm: BridgeReleaseEditForm,
        @unchecked Sendable
    {
        public enum Edit: Sendable {
            case albumPeople(BridgeCreditsEdit)
            case field(BridgeCandidateEditField, String)
            case pressing(BridgePressingFactEdit)
            case labels([BridgeLabelChange])
            case barcodes([BridgeBarcodeChange])
            case album(BridgeAlbumPick)
            case unlink
            case catalog(BridgePressingLink)
            case fileTags
            case clear
            case track(String, BridgeTrackChange)
            case sheetPlace(BridgeSheetPlace)
            case sheetFile
        }

        public typealias Change =
            @Sendable (FakeReleaseEditSnapshot, Edit) throws ->
            FakeReleaseEditSnapshot

        let snapshot: FakeReleaseEditSnapshot
        let isOpening: Bool
        private let line: OwedAnswers
        private let id: String
        private let change: Change

        init(
            line: OwedAnswers,
            releaseId: String,
            snapshot: FakeReleaseEditSnapshot,
            isOpening: Bool = false,
            change: @escaping Change
        ) {
            self.line = line
            id = releaseId
            self.snapshot = snapshot
            self.isOpening = isOpening
            self.change = change
            super.init(noHandle: BridgeReleaseEditForm.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake form needs a test snapshot.")
        }

        public override func releaseId() -> String { id }
        public override func changed() -> Bool { snapshot.changed }
        public override func invalid() -> BridgeValidationReason? {
            snapshot.invalid
        }
        public override func pressingOffers() -> BridgePressingOffers {
            snapshot.pressingOffers
        }
        public override func edit() -> BridgeRawReleaseEdit { snapshot.values }

        public override func withAlbumPeopleEdit(edit: BridgeCreditsEdit)
            -> BridgeReleaseEditForm
        {
            replacing("withAlbumPeopleEdit", "\(edit)", .albumPeople(edit))
        }

        public override func withField(
            field: BridgeCandidateEditField,
            value: String
        ) -> BridgeReleaseEditForm {
            replacing("withField", "\(field), \(value)", .field(field, value))
        }

        public override func withPressingFact(fact: BridgePressingFactEdit)
            -> BridgeReleaseEditForm
        {
            replacing("withPressingFact", "\(fact)", .pressing(fact))
        }

        public override func withLabelChanges(changes: [BridgeLabelChange])
            throws -> BridgeReleaseEditForm
        {
            // Core refuses text typed in a row that is gone.
            try refusable("withLabelChanges", "\(changes)", .labels(changes))
        }

        public override func withBarcodeChanges(
            changes: [BridgeBarcodeChange]
        ) throws -> BridgeReleaseEditForm {
            try refusable(
                "withBarcodeChanges",
                "\(changes)",
                .barcodes(changes)
            )
        }

        public override func withAlbum(pick: BridgeAlbumPick)
            -> BridgeReleaseEditForm
        {
            replacing("withAlbum", "\(pick)", .album(pick))
        }

        public override func unlinked() -> BridgeReleaseEditForm {
            replacing("unlinked", id, .unlink)
        }

        public override func withTrackChange(
            trackId: String,
            change: BridgeTrackChange
        ) throws -> BridgeReleaseEditForm {
            // Core can refuse a track's row.
            try refusable(
                "withTrackChange",
                "\(trackId), \(change)",
                .track(trackId, change)
            )
        }

        public override func withSheetPlace(
            sheetFileId: String,
            place: BridgeSheetPlace
        ) throws -> BridgeReleaseEditForm {
            replacing(
                "withSheetPlace",
                "\(sheetFileId), \(place)",
                .sheetPlace(place)
            )
        }

        public override func withSheetFile(
            sheetFileId: String,
            fileReference: String,
            audioFileId: String?
        ) -> BridgeReleaseEditForm {
            replacing(
                "withSheetFile",
                "\(sheetFileId), \(fileReference), \(String(describing: audioFileId))",
                .sheetFile
            )
        }

        private func replacing(
            _ name: String,
            _ arguments: String,
            _ edit: Edit
        ) -> BridgeReleaseEditForm {
            do {
                return try refusable(name, arguments, edit)
            }
            catch {
                line.fail("The fake editor could not answer \(name): \(error)")
                return self
            }
        }

        /// The form after `edit`, as the test's `change` makes it. A
        /// `BridgeError` the test throws for the change is core's refusal.
        private func refusable(
            _ name: String,
            _ arguments: String,
            _ edit: Edit
        ) throws -> BridgeReleaseEditForm {
            line.record("releaseEdit.\(name)", arguments)
            do {
                return FakeReleaseEditForm(
                    line: line,
                    releaseId: id,
                    snapshot: try change(snapshot, edit),
                    change: change
                )
            }
            catch let refusal as BridgeError {
                throw refusal
            }
            catch {
                line.fail("The fake editor could not answer \(name): \(error)")
                return self
            }
        }
    }
#endif
