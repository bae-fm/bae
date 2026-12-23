import BaeKit
import BaeKitStore

#if DEBUG
    extension StorageSelectionQuery {
        /// A selection read whose answers the caller chose, in core's place,
        /// for shots and tests: the fixture answers each set of ids with what
        /// `answer` returns for it.
        public static func fixed(
            answers: UnansweredCount,
            _ answer:
                @escaping @Sendable (Set<String>) -> BridgeStorageSelection
        ) -> StorageSelectionQuery {
            let requests = FixedRequests<[String]>(answers: answers)
            requests.request([])
            return StorageSelectionQuery(
                setSelected: { requests.request($0) },
                values: PulledValues(
                    read: { answer(Set(try await requests.take())) },
                    cancel: { requests.close() }
                )
            )
        }
    }
#endif
