import BaeKit
import BaeKitStore

#if os(macOS)
    import Foundation
    import Observation

    /// The desktop's live reads of a release's storage: the Storage Manager
    /// inspector's reads of a release and of one of its files, and the
    /// Storage sheet's band and file table. A phone has neither screen, and
    /// its bindings hold none of these reads.
    public final class StorageReads: Sendable, Observable {
        /// The Storage Manager inspector's live read, which names each value
        /// by the request it answers.
        public typealias InspectorQuery = KeyedDetailQuery<
            BridgeStorageInspector, BridgeStorageInspectorRequest
        >
        /// Open the Storage Manager inspector's live read of the one release
        /// its list has among the selected ones: its files beside their
        /// uploads and its entry in each transfer queue, read in core. The
        /// caller sets the request.
        public let storageInspector: @Sendable () -> InspectorQuery
        /// Open the Storage Manager inspector's live read of one release
        /// file, which the inspector's file details show. The caller sets the
        /// file's id.
        public let storageFile: @Sendable () -> DetailQuery<BridgeFile>
        /// Open the Storage sheet's live read of a release's storage band.
        /// The caller sets the release's id.
        public let releaseStorageBand:
            @Sendable () -> DetailQuery<BridgeReleaseStorageBand>
        /// Open the Storage sheet's live read of a release's files, in the
        /// order its file table sorts by, read in core.
        public let releaseFiles: @Sendable () -> ReleaseFilesQuery
        /// What the file manager shows for the original of a release's file,
        /// by the release's id and the file's name: the original, or the
        /// nearest folder above it that is there, as coven's bytes for the
        /// path. Nil when this device has no such original.
        public let originalPlace:
            @Sendable (_ releaseId: String, _ fileName: String) async throws ->
                Data?

        public init(
            storageInspector: @escaping @Sendable () -> InspectorQuery = {
                fatalError("Storage inspector reads are not installed")
            },
            storageFile: @escaping @Sendable () -> DetailQuery<BridgeFile> = {
                fatalError("Storage file reads are not installed")
            },
            releaseStorageBand:
                @escaping @Sendable () -> DetailQuery<BridgeReleaseStorageBand> =
                {
                    fatalError("Storage band reads are not installed")
                },
            releaseFiles: @escaping @Sendable () -> ReleaseFilesQuery = {
                fatalError("Release file reads are not installed")
            },
            originalPlace:
                @escaping @Sendable (_ releaseId: String, _ fileName: String)
                async throws -> Data? = { _, _ in
                    fatalError("Reads of an original's place are not installed")
                }
        ) {
            self.storageInspector = storageInspector
            self.storageFile = storageFile
            self.releaseStorageBand = releaseStorageBand
            self.releaseFiles = releaseFiles
            self.originalPlace = originalPlace
        }

        /// The reads, through `handle`.
        public convenience init(
            handle: any AppHandleProtocol,
            unanswered: UnansweredCount?
        ) {
            self.init(
                storageInspector: {
                    InspectorQuery(
                        handle.transfers().subscribeStorageInspector(),
                        unanswered: unanswered
                    )
                },
                storageFile: {
                    DetailQuery(
                        handle.transfers().subscribeStorageFile(),
                        unanswered: unanswered
                    )
                },
                releaseStorageBand: {
                    DetailQuery(
                        handle.albums().subscribeReleaseStorageBand(),
                        unanswered: unanswered
                    )
                },
                releaseFiles: {
                    ReleaseFilesQuery(
                        handle.albums().subscribeReleaseFiles(),
                        unanswered: unanswered
                    )
                },
                originalPlace: { releaseId, fileName in
                    try await handle.transfers()
                        .originalPlace(
                            releaseId: releaseId,
                            fileName: fileName
                        )
                }
            )
        }
    }
#else
    import Observation

    /// A phone's live read of a release's storage, which its album page shows
    /// as the transfer lines and the menu's Pin or Unpin.
    public final class StorageReads: Sendable, Observable {
        /// Open the live read of a release's storage. The caller sets the
        /// release's id.
        public let releaseStorageBand:
            @Sendable () -> DetailQuery<BridgeReleaseStorageBand>

        public init(
            releaseStorageBand:
                @escaping @Sendable () -> DetailQuery<BridgeReleaseStorageBand> =
                {
                    fatalError("Storage band reads are not installed")
                }
        ) {
            self.releaseStorageBand = releaseStorageBand
        }

        /// The read, through `handle`.
        public convenience init(
            handle: any AppHandleProtocol,
            unanswered: UnansweredCount?
        ) {
            self.init(releaseStorageBand: {
                DetailQuery(
                    handle.albums().subscribeReleaseStorageBand(),
                    unanswered: unanswered
                )
            })
        }
    }
#endif
