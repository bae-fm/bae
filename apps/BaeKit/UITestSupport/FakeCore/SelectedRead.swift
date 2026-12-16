#if DEBUG
    import BaeKitStore

    /// A fake read that owes a snapshot when its selection or selected record changes.
    final class SelectedRead<Snapshot: Sendable>: Sendable {
        private let line: OwedAnswers
        private let setIdCall: String
        private let snapshot: @Sendable (String) throws -> Snapshot
        private let values: PullQueue<Snapshot>
        private let selected = Recorded<String?>(nil)

        init(
            line: OwedAnswers,
            name: String,
            setIdCall: String,
            snapshot: @escaping @Sendable (String) throws -> Snapshot
        ) {
            self.line = line
            self.setIdCall = setIdCall
            self.snapshot = snapshot
            values = PullQueue(line: line, name: name)
        }

        func setId(_ id: String) {
            line.record(setIdCall, id)
            selected.change { selection in
                selection = id
                values.owe(Result { try snapshot(id) })
            }
        }

        func changed(id: String) {
            selected.change { selection in
                if selection == id { values.owe(Result { try snapshot(id) }) }
            }
        }

        func next() async throws -> Snapshot { try await values.next() }

        func cancel() async throws { try await values.cancelWhenHandedOn() }
    }
#endif
