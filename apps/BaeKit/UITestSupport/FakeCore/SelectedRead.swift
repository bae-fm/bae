#if DEBUG
    import BaeKitStore

    /// A fake read that owes a snapshot when its selection or selected record changes.
    final class SelectedRead<ID: Equatable & Sendable, Snapshot: Sendable>:
        Sendable
    {
        private let line: OwedAnswers
        private let setIdCall: String
        private let snapshot: @Sendable (ID) throws -> Snapshot
        private let describeId: @Sendable (ID) -> String
        private let values: PullQueue<Snapshot>
        private let selected = Recorded<ID?>(nil)

        init(
            line: OwedAnswers,
            name: String,
            setIdCall: String,
            describeId: @escaping @Sendable (ID) -> String = {
                String(describing: $0)
            },
            snapshot: @escaping @Sendable (ID) throws -> Snapshot
        ) {
            self.line = line
            self.setIdCall = setIdCall
            self.snapshot = snapshot
            self.describeId = describeId
            values = PullQueue(
                line: line,
                name: name,
                arguments: .nothing,
                owesFirstAnswer: true
            )
        }

        func setId(_ id: ID) {
            line.record(setIdCall, describeId(id))
            values.reads(describeId(id))
            selected.change { selection in
                selection = id
                values.owe(Result { try snapshot(id) })
            }
        }

        func changed(id: ID) {
            selected.change { selection in
                if selection == id { values.owe(Result { try snapshot(id) }) }
            }
        }

        func next() async throws -> Snapshot { try await values.next() }

        func cancel() async throws { try await values.cancelWhenHandedOn() }
    }
#endif
