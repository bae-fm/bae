#if DEBUG
    import BaeKit
    import SwiftUI

    // Fixture support for `AlbumDetailView` and `MacAlbumPanel`.
    // Answers the detail view's album read from the shot albums, injects
    // the services the view tree pulls from the environment, and factors the
    // `MacAlbumPanel` no-op-callback boilerplate shared by its
    // shots into one builder.

    extension PreviewData {
        /// A library whose album detail read answers each id with the shot
        /// album of that id, so `AlbumDetailView` runs its real read.
        static func albumDetailLibrary() -> Library {
            Library(
                albumDetail: {
                    .fixed(answers: UnansweredCount()) { request in
                        albumDetails[request.albumId]?
                            .showing(chosenReleaseId: request.chosenReleaseId)
                    }
                },
                releaseDetail: {
                    .fixed(answers: UnansweredCount()) { id in
                        albumDetails.values.lazy.flatMap(\.releases)
                            .first { $0.id == id }
                    }
                }
            )
        }

        /// Reads whose Storage sheet file table answers with the shot
        /// release's files.
        static func albumDetailStorageReads() -> StorageReads {
            StorageReads(releaseFiles: {
                .fixed(previewReleaseFiles, answers: UnansweredCount())
            })
        }

        static let previewReleaseAudioFormat = BridgeAudioFormat(
            codec: "FLAC",
            sampleRateHz: 44_100,
            bitsPerSample: 16,
            bitrateKbps: nil,
            channels: 2
        )

        static let previewReleaseCoverFile = BridgeFile(
            id: "f-cover",
            originalFilename: "cover.jpg",
            name: "cover.jpg",
            folder: nil,
            kind: .image(format: "JPEG"),
            fileSize: 2_450_000,
            contentType: "image/jpeg",
            isImage: true,
            audioFormat: nil
        )

        /// Audio + cover files for the storage sheet's file table.
        static let previewReleaseFiles: [BridgeFile] = [
            BridgeFile(
                id: "f-1",
                originalFilename: "01 - Track Title.flac",
                name: "01 - Track Title.flac",
                folder: nil,
                kind: .audio(format: "FLAC"),
                fileSize: 38_400_000,
                contentType: "Audio",
                isImage: false,
                audioFormat: previewReleaseAudioFormat
            ),
            BridgeFile(
                id: "f-2",
                originalFilename: "02 - Track Title.flac",
                name: "02 - Track Title.flac",
                folder: nil,
                kind: .audio(format: "FLAC"),
                fileSize: 41_100_000,
                contentType: "Audio",
                isImage: false,
                audioFormat: previewReleaseAudioFormat
            ),
            previewReleaseCoverFile,
        ]
    }

    extension View {
        /// Injects every service the `AlbumDetailView` tree reads from the
        /// environment so its real body — and the modal sheets it can present
        /// (images, the release editor, storage) — render without a
        /// missing-environment trap. The helper injects eight `.stub` domain
        /// services, a `Library` that returns the shot albums when the view
        /// reads an album, a projection store over another such library, the four services
        /// the modal sheets read (`Importer`, `ImportStore`, `OutboxStore`,
        /// `ConfigStore`), and a new `PlaybackStore` and `UiStore`. The helper rebuilds no part of
        /// the view.
        @MainActor
        func albumDetailPreviewEnvironment() -> some View {
            // Each call builds its own library over the same shot albums:
            // the missing-environment audit resolves a call's return type,
            // and no local binding inside an environment modifier.
            self
                .environment(ImageStore.stub())
                .environment(Playback.stub())
                .environment(Queue.stub())
                .environment(PreviewData.albumDetailLibrary())
                .environment(PreviewData.albumDetailStorageReads())
                .environment(AlbumDetailsReads())
                .environment(
                    LibraryProjectionStore(
                        library: PreviewData.albumDetailLibrary()
                    )
                )
                .environment(ReleaseEditor.stub())
                .environment(Sync.stub())
                .environment(Downloads.stub())
                .environment(TrackSave.stub())
                .environment(Outputs.stub())
                .environment(Importer.stub())
                .environment(PlaybackStore())
                .environment(UiStore())
                .environment(SettingsNavigation())
                .environment(\.openSettingsWindow, OpenSettingsWindowAction {})
                .environment(\.pointerOverLink, nil)
                .environment(ImportStore())
                .environment(OutboxStore(uploadsPaused: false))
                .environment(PreviewData.configStore())
        }
    }
#endif
