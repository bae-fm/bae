#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The catalogs' combined reads that the app opened, and the answers that a
    /// test changed.
    final class FakeCatalogPeopleReads: Sendable {
        private let changed = Recorded<
            [String: Result<BridgeCatalogPeopleState, BridgeError>]
        >([:])
        private let opened = CallLog<FakeCatalogPeopleRead>()

        /// The read for `name`, which answers what the test changed it to, or
        /// else `fixtureAnswer`.
        func open(
            line: OwedAnswers,
            name: String,
            fixtureAnswer: Result<BridgeCatalogPeopleState, BridgeError>?
        ) throws -> FakeCatalogPeopleRead {
            guard let answer = changed.value[name] ?? fixtureAnswer else {
                throw line.fail(
                    "The test gave no catalog people answer for \(name)"
                )
            }
            let read = FakeCatalogPeopleRead(
                line: line,
                name: name,
                answer: answer
            )
            opened.record(read)
            return read
        }

        /// Changes the answer for `name`, which its open reads then owe.
        func publish(
            _ answer: Result<BridgeCatalogPeopleState, BridgeError>,
            for name: String
        ) {
            changed.change { $0[name] = answer }
            for read in opened.all where read.name == name {
                read.owe(answer)
            }
        }
    }

    /// The catalogs' combined search answer for an artist picker.
    final class FakeCatalogPeopleRead: CatalogPeopleSubscription,
        @unchecked Sendable
    {
        /// The name the read searches for.
        let name: String
        private let values: PullQueue<BridgeCatalogPeopleState>

        init(
            line: OwedAnswers,
            name: String,
            answer: Result<BridgeCatalogPeopleState, BridgeError>
        ) {
            self.name = name
            values = PullQueue(
                line: line,
                name: "CatalogPeopleSubscription",
                arguments: .of("\(name)"),
                owesFirstAnswer: true
            )
            super.init(noHandle: CatalogPeopleSubscription.NoHandle())
            owe(answer)
        }

        /// The next pull answers `answer`, once the test hands it on.
        func owe(_ answer: Result<BridgeCatalogPeopleState, BridgeError>) {
            values.owe(answer.mapError { $0 as any Error })
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake catalog people read needs an answer.")
        }

        override func next() async throws -> BridgeCatalogPeopleState {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }
#endif
