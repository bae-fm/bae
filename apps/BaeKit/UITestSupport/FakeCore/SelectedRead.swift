#if DEBUG
    import BaeKitStore

    /// A fake read that owes a snapshot when its selection or selected record changes.
    final class SelectedRead<
        ID: Equatable & Sendable,
        Snapshot: Equatable & Sendable
    >: Sendable {
        private let line: OwedAnswers
        private let setIdCall: String
        private let snapshot: @Sendable (ID) throws -> Snapshot
        private let describeId: @Sendable (ID) -> String
        private let values: PullQueue<Snapshot>
        private let selected = Recorded<ID?>(nil)
        /// The last answer owed, which a change that leaves the answer as it
        /// was owes no second time, as core's live queries do.
        private let owed = Recorded<Snapshot?>(nil)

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
                owe(Result { try snapshot(id) })
            }
        }

        /// Selects `id` when nothing is selected yet, and records no call: what
        /// a read answers that is pulled before the app names a selection.
        func selectIfNone(_ id: ID) {
            selected.change { selection in
                guard selection == nil else { return }
                selection = id
                owe(Result { try snapshot(id) })
            }
        }

        func changed(id: ID) { changed { $0 == id } }

        func changed(where matches: (ID) -> Bool) {
            selected.change { selection in
                if let selection, matches(selection) {
                    let answer = Result { try snapshot(selection) }
                    if case .success(let value) = answer, value == owed.value {
                        return
                    }
                    owe(answer)
                }
            }
        }

        private func owe(_ answer: Result<Snapshot, any Error>) {
            owed.change { $0 = try? answer.get() }
            values.owe(answer)
        }

        func next() async throws -> Snapshot { try await values.next() }

        func cancel() async throws { try await values.cancelWhenHandedOn() }
    }
#endif
