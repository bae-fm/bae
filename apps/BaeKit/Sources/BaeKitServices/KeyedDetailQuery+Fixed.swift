import BaeKitStore

#if DEBUG
    extension KeyedDetailQuery {
        /// A read over fixed details, for shots and tests: every id is
        /// answered with what `lookup` finds for it.
        public static func fixed(
            answers: UnansweredCount,
            _ lookup: @escaping @Sendable (Id) -> Value?
        ) -> KeyedDetailQuery<Value, Id> {
            let requests = FixedRequests<Id>(answers: answers)
            return KeyedDetailQuery(
                setId: { requests.request($0) },
                values: PulledValues(
                    read: {
                        let id = try await requests.take()
                        return KeyedDetailDelivery(id: id, value: lookup(id))
                    },
                    cancel: { requests.close() }
                )
            )
        }
    }
#endif
