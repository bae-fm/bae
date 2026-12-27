#if DEBUG && os(macOS)
    import BaeKit
    import Foundation

    /// The eight reads of the selected import candidate, each answering one
    /// part of the candidate the test set for the key the app selects.
    enum FakeImportCandidateReads {

        /// Where the candidate stands.
        final class Head: ImportCandidateHeadSubscription, @unchecked Sendable {
            private let read:
                SelectedRead<Data, BridgeImportCandidateHeadSnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.read(
                    name: "ImportCandidateHeadSubscription",
                    setIdCall: "importCandidateHead.setId"
                ) { id, candidate in
                    BridgeImportCandidateHeadSnapshot(
                        id: id,
                        value: candidate?.head
                    )
                }
                super.init(noHandle: ImportCandidateHeadSubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: Data) throws { read.setId(id) }

            override func next() async throws
                -> BridgeImportCandidateHeadSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The summary of the candidate's draft.
        final class Summary: ImportCandidateSummarySubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<Data, BridgeImportCandidateSummarySnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.read(
                    name: "ImportCandidateSummarySubscription",
                    setIdCall: "importCandidateSummary.setId"
                ) { id, candidate in
                    BridgeImportCandidateSummarySnapshot(
                        id: id,
                        value: candidate?.summary
                    )
                }
                super
                    .init(
                        noHandle: ImportCandidateSummarySubscription.NoHandle()
                    )
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: Data) throws { read.setId(id) }

            override func next() async throws
                -> BridgeImportCandidateSummarySnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The album artists of the candidate's draft.
        final class AlbumArtists: ImportCandidateAlbumArtistsSubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<Data, BridgeImportCandidateAlbumArtistsSnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.read(
                    name: "ImportCandidateAlbumArtistsSubscription",
                    setIdCall: "importCandidateAlbumArtists.setId"
                ) { id, candidate in
                    BridgeImportCandidateAlbumArtistsSnapshot(
                        id: id,
                        value: candidate?.albumArtists
                    )
                }
                super
                    .init(
                        noHandle:
                            ImportCandidateAlbumArtistsSubscription.NoHandle()
                    )
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: Data) throws { read.setId(id) }

            override func next() async throws
                -> BridgeImportCandidateAlbumArtistsSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The tracks of the candidate's draft.
        final class Tracks: ImportCandidateTracksSubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<Data, BridgeImportCandidateTracksSnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.read(
                    name: "ImportCandidateTracksSubscription",
                    setIdCall: "importCandidateTracks.setId"
                ) { id, candidate in
                    BridgeImportCandidateTracksSnapshot(
                        id: id,
                        value: candidate?.tracks
                    )
                }
                super
                    .init(
                        noHandle: ImportCandidateTracksSubscription.NoHandle()
                    )
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: Data) throws { read.setId(id) }

            override func next() async throws
                -> BridgeImportCandidateTracksSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The candidate's files that no track plays from.
        final class Files: ImportCandidateFilesSubscription, @unchecked Sendable
        {
            private let read:
                SelectedRead<Data, BridgeImportCandidateFilesSnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.read(
                    name: "ImportCandidateFilesSubscription",
                    setIdCall: "importCandidateFiles.setId"
                ) { id, candidate in
                    BridgeImportCandidateFilesSnapshot(
                        id: id,
                        value: candidate?.files
                    )
                }
                super
                    .init(noHandle: ImportCandidateFilesSubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: Data) throws { read.setId(id) }

            override func next() async throws
                -> BridgeImportCandidateFilesSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The images of the candidate's folder.
        final class Images: ImportCandidateImagesSubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<Data, BridgeImportCandidateImagesSnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.read(
                    name: "ImportCandidateImagesSubscription",
                    setIdCall: "importCandidateImages.setId"
                ) { id, candidate in
                    BridgeImportCandidateImagesSnapshot(
                        id: id,
                        value: candidate?.images
                    )
                }
                super
                    .init(
                        noHandle: ImportCandidateImagesSubscription.NoHandle()
                    )
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: Data) throws { read.setId(id) }

            override func next() async throws
                -> BridgeImportCandidateImagesSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The album the candidate's draft files under.
        final class FiledAlbum: ImportCandidateFiledAlbumSubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<Data, BridgeImportCandidateFiledAlbumSnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.read(
                    name: "ImportCandidateFiledAlbumSubscription",
                    setIdCall: "importCandidateFiledAlbum.setId"
                ) { id, candidate in
                    BridgeImportCandidateFiledAlbumSnapshot(
                        id: id,
                        value: candidate?.filedAlbum
                    )
                }
                super
                    .init(
                        noHandle:
                            ImportCandidateFiledAlbumSubscription.NoHandle()
                    )
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: Data) throws { read.setId(id) }

            override func next() async throws
                -> BridgeImportCandidateFiledAlbumSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The audio the candidate's draft leaves out.
        final class LeftOut: ImportCandidateLeftOutSubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<Data, BridgeImportCandidateLeftOutSnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.read(
                    name: "ImportCandidateLeftOutSubscription",
                    setIdCall: "importCandidateLeftOut.setId"
                ) { id, candidate in
                    BridgeImportCandidateLeftOutSnapshot(
                        id: id,
                        value: candidate?.leftOut
                    )
                }
                super
                    .init(
                        noHandle: ImportCandidateLeftOutSubscription.NoHandle()
                    )
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: Data) throws { read.setId(id) }

            override func next() async throws
                -> BridgeImportCandidateLeftOutSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The choices of the FILE line an open menu lists.
        final class SheetLineChoices: SheetLineChoicesSubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<BridgeSheetLineId, BridgeSheetLineChoicesSnapshot>

            init(_ candidates: FakeImportCandidates) {
                read = candidates.sheetLineChoices()
                super.init(noHandle: SheetLineChoicesSubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(_:)")
            }

            override func setId(id: BridgeSheetLineId) throws {
                read.setId(id)
            }

            override func next() async throws -> BridgeSheetLineChoicesSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }
    }
#endif
