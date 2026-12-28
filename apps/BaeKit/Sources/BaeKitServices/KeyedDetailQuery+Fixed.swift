import BaeKitStore

#if DEBUG
    extension KeyedDetailQuery {
        /// A read over fixed details, for shots and tests: every id is
        /// answered with what `lookup` finds for it, and a read whose `lookup`
        /// throws fails with that error.
        public static func fixed(
            answers: UnansweredCount,
            _ lookup: @escaping @Sendable (Id) throws -> Value?
        ) -> KeyedDetailQuery<Value, Id> {
            let requests = FixedRequests<Id>(answers: answers)
            return KeyedDetailQuery(
                setId: { requests.request($0) },
                values: PulledValues(
                    read: {
                        let id = try await requests.take()
                        return KeyedDetailDelivery(
                            id: id,
                            value: try lookup(id)
                        )
                    },
                    cancel: { requests.close() }
                )
            )
        }
    }
#endif
