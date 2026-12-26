#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    #if os(macOS)
        // One override for each call of the bridge's import list object that
        // the tests use.
        // swiftlint:disable type_body_length
        /// The import tab's list and the answers set by its test.
        public final class FakeImportList: ImportList, @unchecked Sendable {
            private let line: OwedAnswers

            public let fixture = Recorded<Fixture?>(nil)
            public let countRequests = CallLog<BridgeImportListRequest>()
            public let selectionWrites = CallLog<[Data]>()
            /// The release on top that each view change was asked about.
            public let viewChangeTops = CallLog<Data?>()
            public let allKeys = Recorded<
                (@Sendable (BridgeImportListRequest) throws -> [Data])?
            >(nil)
            public let rangeKeys = Recorded<RangeKeysAnswer?>(nil)
            /// The release core answers as the first being identified.
            public let firstIdentifying = Recorded<Data?>(nil)
            public let releaseBesideAnswer = Recorded<ReleaseBesideAnswer?>(
                nil
            )
            public let extendBesideAnswer = Recorded<ExtendBesideAnswer?>(nil)
            public let releaseTypedAnswer = Recorded<ReleaseTypedAnswer?>(nil)
            public typealias RevealAnswer =
                @Sendable (BridgeImportListRequest, Data)
                throws -> BridgeImportListReveal?
            /// What core answers a reveal with, when the release shows under
            /// another request than the one asked about. With none set, a
            /// reveal finds the release in the rows of the request.
            public let revealAnswer = Recorded<RevealAnswer?>(nil)
            public let selectionSummary = Recorded<
                (@Sendable ([Data]) throws -> BridgeSelectionSummary)?
            >(nil)
            public typealias SelectionActionAnswer =
                @Sendable (
                    BridgeImportListRequest, BridgeCandidateAction, [Data]
                )
                throws -> [BridgeSelectionActionFailure]
            public let selectionAction = Recorded<SelectionActionAnswer?>(nil)
            /// The release core answers a combination of the selected rows
            /// with.
            public let combination = Recorded<
                (@Sendable ([Data]) throws -> Data)?
            >(nil)
            /// The folders core answers the selected rows are read from.
            public let selectionFolders = Recorded<
                (@Sendable ([Data]) throws -> [Data])?
            >(nil)
            /// The releases core answers a separation of the selected row
            /// with.
            public let separation = Recorded<
                (@Sendable ([Data]) throws -> [Data])?
            >(nil)
            private let rowReads =
                CallLog<(BridgeImportListRequest, FakeImportListView)>()
            private let countReads =
                CallLog<(BridgeImportListRequest, FakeImportListCount)>()
            private let selectionReads = CallLog<FakeImportSelection>()
            private let filterReads = CallLog<FakeImportFilterEntries>()

            public init(line: OwedAnswers) {
                self.line = line
                super.init(noHandle: ImportList.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake area is made by init(line:)")
            }

            public override func subscribeListView(
                request: BridgeImportListRequest,
                rows: BridgeRowsOnScreen
            ) throws -> ImportListViewSubscription {
                line.record(
                    "importList.subscribeListView",
                    "\(FakeImportList.recorded(request)), \(rows.recorded)"
                )
                let answer = try answer(request)
                let read = FakeImportListView(
                    line: line,
                    arguments: .of(FakeImportList.recorded(request)),
                    rows: answer.rows,
                    shown: rows,
                    pages: fixture.value?.pages ?? false
                )
                rowReads.record((request, read))
                return read
            }

            public override func subscribeListCount(
                request: BridgeImportListRequest
            )
                throws -> ImportListCountSubscription
            {
                line.record(
                    "importList.subscribeListCount",
                    FakeImportList.recorded(request)
                )
                countRequests.record(request)
                let answer = try answer(request)
                let read = FakeImportListCount(
                    line: line,
                    arguments: .of(FakeImportList.recorded(request))
                )
                countReads.record((request, read))
                read.values.owe(answer.count)
                return read
            }

            public override func viewChange(
                before: BridgeImportListRequest,
                after: BridgeImportListRequest,
                selected: [Data],
                top: Data?
            ) async throws -> BridgeImportListViewChange {
                viewChangeTops.record(top)
                return try await line.cancellableCall(
                    "importList.viewChange",
                    "\(FakeImportList.recorded(before)), \(FakeImportList.recorded(after)), \(selected.map { $0.base64EncodedString() })"
                ) {
                    guard let fixture = fixture.value else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The fake import list has no view change fixture."
                        )
                    }
                    var change = try fixture.change(before, after, selected)
                    if case .inPlace = change.opening {
                        let rows = try answer(after).rows
                        change.opening = .inPlace(
                            position:
                                top.flatMap {
                                    ImportListHandle.position(of: $0, in: rows)
                                }
                                .map(UInt64.init)
                        )
                    }
                    return change
                }
            }

            public override func revealCandidate(
                request: BridgeImportListRequest,
                candidateKey: Data
            ) async throws -> BridgeImportListReveal? {
                try await line.cancellableCall(
                    "importList.revealCandidate",
                    "\(FakeImportList.recorded(request)), \(candidateKey.base64EncodedString())"
                ) {
                    if let revealed = revealAnswer.value {
                        return try revealed(request, candidateKey)
                    }
                    return
                        ImportListHandle.position(
                            of: candidateKey,
                            in: try answer(request).rows
                        )
                        .map {
                            BridgeImportListReveal(
                                request: request,
                                position: UInt64($0)
                            )
                        }
                }
            }

            public override func firstIdentifyingCandidate(
                order: BridgeImportListOrder
            ) async throws -> Data? {
                try await line.cancellableCall(
                    "importList.firstIdentifyingCandidate",
                    "\(order)"
                ) {
                    firstIdentifying.value
                }
            }

            public override func subscribeSummary() -> ImportSummarySubscription
            {
                let read = FakeImportSummary(line: line)
                read.values.owe(
                    fixture.value?.summary
                        ?? BridgeImportQueueSummary(
                            hasWatchedFolders: false,
                            hasGroups: false
                        )
                )
                return read
            }

            public override func subscribeFilterEntries()
                -> ImportFilterEntriesSubscription
            {
                line.record("importList.subscribeFilterEntries")
                let read = FakeImportFilterEntries(line: line)
                read.values.owe(fixture.value?.entries ?? [])
                filterReads.record(read)
                return read
            }

            /// Owes `entries` to each read of Found's filter entries.
            public func publishFilterEntries(
                _ entries: [BridgePendingFilterEntry]
            ) {
                for read in filterReads.all { read.values.owe(entries) }
            }

            public override func subscribeSelection()
                -> ImportSelectionSubscription
            {
                let empty = BridgeSelectionSummary(
                    count: 0,
                    single: nil,
                    offers: []
                )
                let read = FakeImportSelection(line: line) {
                    [selectionWrites, selectionSummary] selected in
                    selectionWrites.record(selected)
                    guard !selected.isEmpty else { return empty }
                    guard let answer = selectionSummary.value else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The fake import list has no selection summary."
                        )
                    }
                    return try answer(selected)
                }
                selectionReads.record(read)
                read.values.owe(empty)
                return read
            }

            public override func keys(request: BridgeImportListRequest)
                async throws -> [Data]
            {
                try await line.cancellableCall(
                    "importList.keys",
                    FakeImportList.recorded(request)
                ) {
                    try set(allKeys, for: "Select All")(request)
                }
            }

            public override func keysBetween(
                request: BridgeImportListRequest,
                from: Data,
                to: Data
            ) async throws -> [Data] {
                let endpoints = [from, to].map { $0.base64EncodedString() }
                let arguments =
                    "\(FakeImportList.recorded(request)), \(endpoints.joined(separator: ", "))"
                return try await line.cancellableCall(
                    "importList.keysBetween",
                    arguments
                ) {
                    try set(rangeKeys, for: "selecting a range")(
                        request,
                        from,
                        to
                    )
                }
            }

            public override func releaseBeside(
                request: BridgeImportListRequest,
                keys: [Data],
                top: UInt64,
                upward: Bool
            ) async throws -> BridgeImportListRelease? {
                let from = keys.map { $0.base64EncodedString() }
                let arguments =
                    "\(FakeImportList.recorded(request)), \(from), \(top), \(upward)"
                return try await line.cancellableCall(
                    "importList.releaseBeside",
                    arguments
                ) {
                    try set(releaseBesideAnswer, for: "an arrow key")(
                        request,
                        keys,
                        top,
                        upward
                    )
                }
            }

            public override func extendBeside(
                request: BridgeImportListRequest,
                keys: [Data],
                anchor: Data?,
                top: UInt64,
                upward: Bool
            ) async throws -> BridgeImportListExtension? {
                let from = keys.map { $0.base64EncodedString() }
                let held = anchor?.base64EncodedString() ?? "no anchor"
                let arguments =
                    "\(FakeImportList.recorded(request)), \(from), \(held), \(top), \(upward)"
                return try await line.cancellableCall(
                    "importList.extendBeside",
                    arguments
                ) {
                    try set(extendBesideAnswer, for: "Shift with an arrow key")(
                        request,
                        keys,
                        anchor,
                        top,
                        upward
                    )
                }
            }

            public override func releaseTyped(
                request: BridgeImportListRequest,
                keys: [Data],
                typed: String,
                keepsSelected: Bool
            ) async throws -> BridgeImportListRelease? {
                let from = keys.map { $0.base64EncodedString() }
                let arguments =
                    "\(FakeImportList.recorded(request)), \(from), \(typed), \(keepsSelected)"
                return try await line.cancellableCall(
                    "importList.releaseTyped",
                    arguments
                ) {
                    try set(releaseTypedAnswer, for: "typing in the list")(
                        request,
                        keys,
                        typed,
                        keepsSelected
                    )
                }
            }

            public override func selectionSourceFolders(
                request: BridgeImportListRequest,
                selected: [Data]
            ) async throws -> [Data] {
                let paths = selected.map { $0.base64EncodedString() }
                let arguments =
                    "\(FakeImportList.recorded(request)), \(paths)"
                return try await line.cancellableCall(
                    "importList.selectionSourceFolders",
                    arguments
                ) {
                    try set(
                        selectionFolders,
                        for: "revealing the selection"
                    )(selected)
                }
            }

            public override func combineSelection(
                request: BridgeImportListRequest,
                selected: [Data]
            ) async throws -> Data {
                let paths = selected.map { $0.base64EncodedString() }
                let arguments =
                    "\(FakeImportList.recorded(request)), \(paths)"
                return try await line.cancellableWrite(
                    "importList.combineSelection",
                    arguments
                ) {
                    try set(combination, for: "combining the selection")(
                        selected
                    )
                }
            }

            public override func separateSelection(
                request: BridgeImportListRequest,
                selected: [Data]
            ) async throws -> [Data] {
                let paths = selected.map { $0.base64EncodedString() }
                let arguments =
                    "\(FakeImportList.recorded(request)), \(paths)"
                return try await line.cancellableWrite(
                    "importList.separateSelection",
                    arguments
                ) {
                    try set(separation, for: "separating the selection")(
                        selected
                    )
                }
            }

            public override func selectionActionProgress()
                -> ImportFastValueStream
            {
                line.record("importList.selectionActionProgress")
                // The action opens this stream off the main thread. Its pull
                // waits for cancellation and owes no turn on the answer line.
                return FakeImportFastValueStream(line: line, registered: false)
            }

            public override func runSelectionAction(
                request: BridgeImportListRequest,
                action: BridgeCandidateAction,
                selected: [Data]
            ) async throws -> [BridgeSelectionActionFailure] {
                let paths = selected.map { $0.base64EncodedString() }
                let arguments =
                    "\(FakeImportList.recorded(request)), \(action), \(paths)"
                return try await line.cancellableWrite(
                    "importList.runSelectionAction",
                    arguments
                ) {
                    try set(selectionAction, for: "a selection action")(
                        request,
                        action,
                        selected
                    )
                }
            }
        }
        // swiftlint:enable type_body_length

        extension FakeImportList {
            public typealias RangeKeysAnswer =
                @Sendable (BridgeImportListRequest, Data, Data) throws -> [Data]

            /// The answer for the release an arrow key picks: the request,
            /// the releases it moves from, the position at the top of the
            /// view, and whether it moves up.
            public typealias ReleaseBesideAnswer =
                @Sendable (BridgeImportListRequest, [Data], UInt64, Bool)
                throws -> BridgeImportListRelease?

            /// The answer for typed letters: the request, the selected
            /// releases, the letters, and whether the first selected release
            /// is searched too.
            public typealias ReleaseTypedAnswer =
                @Sendable (BridgeImportListRequest, [Data], String, Bool)
                throws -> BridgeImportListRelease?

            /// The answer for what Shift with an arrow key changes: the
            /// request, the releases it moves from, the release picked last
            /// without Shift, the position at the top of the view, and
            /// whether it moves up.
            public typealias ExtendBesideAnswer =
                @Sendable (
                    BridgeImportListRequest, [Data], Data?, UInt64, Bool
                )
                throws -> BridgeImportListExtension?

            /// The answer the test set in `answer`; throws when it set none
            /// for `asked`.
            private func set<Value>(
                _ answer: Recorded<Value?>,
                for asked: String
            ) throws -> Value {
                guard let value = answer.value else {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail:
                            "The fake import list has no answer for \(asked)."
                    )
                }
                return value
            }

            public func publishSelection(_ summary: BridgeSelectionSummary) {
                for read in selectionReads.all { read.values.owe(summary) }
            }

            public func publish(
                _ answer: Answer,
                for request: BridgeImportListRequest
            ) {
                for (readRequest, read) in rowReads.all
                where readRequest == request {
                    read.deliver(answer.rows)
                }
                for (readRequest, read) in countReads.all
                where readRequest == request {
                    read.values.owe(answer.count)
                }
            }

            /// Owes a failed read of the rows to each view of `request`.
            public func publish(
                failure error: any Error,
                for request: BridgeImportListRequest
            ) {
                for (readRequest, read) in rowReads.all
                where readRequest == request {
                    read.values.owe(failure: error)
                }
            }

            private func answer(_ request: BridgeImportListRequest) throws
                -> Answer
            {
                if let fixture = fixture.value {
                    return try fixture.list(request)
                }
                return Answer(
                    rows: [],
                    count: BridgeImportListCount(
                        rows: 0,
                        narrowed: nil,
                        tabs: BridgeTriageTabCounts(
                            pending: 0,
                            done: 0,
                            skipped: 0
                        )
                    )
                )
            }

            /// `request` as the call log writes it: `Data` describes itself
            /// by its length, so the folded groups' paths follow in base64.
            public static func recorded(_ request: BridgeImportListRequest)
                -> String
            {
                let groups =
                    switch request.folds {
                    case .only(let groups), .allBut(let groups): groups
                    }
                guard !groups.isEmpty else { return "\(request)" }
                let paths = groups.map {
                    "\($0.watchedFolderPath.base64EncodedString()):\($0.relativeFolder.base64EncodedString())"
                }
                return "\(request) folded \(paths)"
            }

            public struct Fixture: Sendable {
                let summary: BridgeImportQueueSummary
                let entries: [BridgePendingFilterEntry]
                let pages: Bool
                let list: @Sendable (BridgeImportListRequest) throws -> Answer
                let change:
                    @Sendable (
                        BridgeImportListRequest, BridgeImportListRequest, [Data]
                    ) throws -> BridgeImportListViewChange

                public init(
                    summary: BridgeImportQueueSummary,
                    entries: [BridgePendingFilterEntry],
                    pages: Bool = false,
                    list:
                        @escaping @Sendable (BridgeImportListRequest) throws ->
                        Answer,
                    change:
                        @escaping @Sendable (
                            BridgeImportListRequest, BridgeImportListRequest,
                            [Data]
                        ) throws -> BridgeImportListViewChange
                ) {
                    self.summary = summary
                    self.entries = entries
                    self.pages = pages
                    self.list = list
                    self.change = change
                }
            }

            public struct Answer: Sendable {
                let rows: [BridgeImportListItem]
                public let count: BridgeImportListCount

                public init(
                    rows: [BridgeImportListItem],
                    count: BridgeImportListCount
                ) {
                    self.rows = rows
                    self.count = count
                }
            }
        }
    #endif
#endif
