import BaeKit
import BaeKitStore

#if DEBUG
    extension ReleaseFilesQuery {
        /// A read over fixed files, for shots and tests: every request is
        /// answered with `files` as given, whatever order it asks for.
        public static func fixed(
            _ files: [BridgeFile],
            answers: UnansweredCount
        ) -> ReleaseFilesQuery {
            let requests = FixedRequests<BridgeReleaseFilesRequest?>(
                answers: answers
            )
            return ReleaseFilesQuery(
                setRequest: { requests.request($0) },
                values: PulledValues(
                    read: {
                        BridgeReleaseFilesSnapshot(
                            request: try await requests.take(),
                            files: files
                        )
                    },
                    cancel: { requests.close() }
                )
            )
        }
    }
#endif
