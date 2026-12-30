import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Foundation
import Observation
import os.log

private let importSelectionLogger = Logger.bae("ImportSelection")

/// What runs over the selection, from its press until it ends.
public enum RunningSelectionAction {
    /// A bulk action over the rows: what it does, and the stream of how far
    /// it has got, which only the native line drawing it reads.
    case overRows(
        BridgeCandidateAction,
        progress: LatestSource<BridgeSelectionActionProgress>
    )
    /// Combining the rows into one release, for which core reports no
    /// progress.
    case combination
}

/// Which pane the import window shows beside its list.
public enum ImportSelectionPane: Equatable, Sendable {
    /// No folder is selected.
    case nothing
    /// One folder is selected.
    case folder
    /// One folder that failed validation is selected.
    case failedFolder
    /// Several rows are selected.
    case several

    init(_ summary: BridgeSelectionSummary) {
        if summary.count > 1 {
            self = .several
            return
        }
        self =
            switch summary.single {
            case .candidate: .folder
            case .invalidCandidate: .failedFolder
            case nil: .nothing
            }
    }
}

/// The calls the selection makes, as values a test can replace. Each goes to
/// the import list with the request the sidebar shows and the keys the screen
/// keeps selected.
struct ImportSelectionOperations: Sendable {
    /// The keys of the rows the list `request` shows from one row to another,
    /// both included: what Shift-clicking a row selects.
    let keysBetween:
        @Sendable (BridgeImportListRequest, Data, Data) async throws -> [Data]
    /// The keys of every row the list `request` shows: what Select All
    /// selects.
    let allKeys: @Sendable (BridgeImportListRequest) async throws -> [Data]
    /// The release an arrow key picks in the list `request` shows, from the
    /// releases it moves from, the position at the top of the view, and
    /// whether it moves up.
    let releaseBeside:
        @Sendable (BridgeImportListRequest, [Data], UInt64, Bool) async throws
            -> BridgeImportListRelease?
    /// What Shift with an arrow key changes in the list `request` shows: the
    /// release the key picks, as `releaseBeside` answers, the releases from
    /// the one picked last without Shift to it, and the release the key
    /// leaves.
    let extendBeside:
        @Sendable (BridgeImportListRequest, [Data], Data?, UInt64, Bool)
            async throws -> BridgeImportListExtension?
    /// The release typed letters name in the list `request` shows with the
    /// keys selected, searched from the first of them when the flag keeps it
    /// and from below it otherwise.
    let releaseTyped:
        @Sendable (BridgeImportListRequest, [Data], String, Bool) async throws
            -> BridgeImportListRelease?
    let sourceFolders:
        @Sendable (BridgeImportListRequest, [Data]) async throws -> [Data]
    let combine:
        @Sendable (BridgeImportListRequest, [Data]) async throws -> Data
    let separate:
        @Sendable (BridgeImportListRequest, [Data]) async throws -> [Data]
    /// A new stream for one action's progress: unfed until `run` feeds it
    /// from the list it runs on.
    let progressStream:
        @Sendable () -> LatestStream<
            BridgeSelectionActionProgress
        >
    let run:
        @Sendable (
            BridgeImportListRequest,
            BridgeCandidateAction,
            [Data],
            LatestStream<BridgeSelectionActionProgress>
        ) async throws -> [BridgeSelectionActionFailure]

    static func live(
        list: any ImportListProtocol,
        bugReporter: BugReports
    ) -> ImportSelectionOperations {
        ImportSelectionOperations(
            keysBetween: { request, from, to in
                try await list.keysBetween(request: request, from: from, to: to)
            },
            allKeys: { try await list.keys(request: $0) },
            releaseBeside: { request, keys, top, upward in
                try await list.releaseBeside(
                    request: request,
                    keys: keys,
                    top: top,
                    upward: upward
                )
            },
            extendBeside: { request, keys, anchor, top, upward in
                try await list.extendBeside(
                    request: request,
                    keys: keys,
                    anchor: anchor,
                    top: top,
                    upward: upward
                )
            },
            releaseTyped: { request, keys, typed, keepsSelected in
                try await list.releaseTyped(
                    request: request,
                    keys: keys,
                    typed: typed,
                    keepsSelected: keepsSelected
                )
            },
            sourceFolders: {
                try await list.selectionSourceFolders(
                    request: $0,
                    selected: $1
                )
            },
            combine: {
                try await list.combineSelection(request: $0, selected: $1)
            },
            separate: {
                try await list.separateSelection(request: $0, selected: $1)
            },
            progressStream: { .bulkActionProgress() },
            run: { request, action, selected, progress in
                let feed = progress.feed(
                    from: list,
                    bugReporter: bugReporter
                )
                defer { feed.cancel() }
                return try await list.runSelectionAction(
                    request: request,
                    action: action,
                    selected: selected
                )
            }
        )
    }

    /// Operations that change nothing, for shots and tests that never act
    /// on the selection.
    static let inert = ImportSelectionOperations(
        keysBetween: { _, _, _ in [] },
        allKeys: { _ in [] },
        releaseBeside: { _, _, _, _ in nil },
        extendBeside: { _, _, _, _, _ in nil },
        releaseTyped: { _, _, _, _ in nil },
        sourceFolders: { _, _ in [] },
        combine: { _, _ in throw StubError.notImplemented },
        separate: { _, _ in throw StubError.notImplemented },
        progressStream: { .bulkActionProgress() },
        run: { _, _, _, _ in [] }
    )
}

/// The import list's selection, which the screen keeps: the keys of the rows
/// the person selected. Each row the table draws takes its highlight from
/// them. ImportSelection asks core's live read about these keys, and the read
/// says what the selected rows hold and which actions they offer, whether or
/// not the list shows them. Each action sends the keys, and core acts on the
/// ones the list shows.
@MainActor
@Observable
public final class ImportSelection {
    /// The keys of the rows the person selected. A row the list hides by a
    /// change to the row itself keeps its key here.
    public private(set) var keys: Set<Data> = []
    /// The releases the arrow keys and Shift gestures move from.
    @ObservationIgnored
    public private(set) var picked: Picked<Data>?
    /// The typed letters AppKit handed over last, and the number of their run
    /// of typing.
    @ObservationIgnored
    private var typed = (text: "", run: 0)
    /// The release typed letters last selected, and the run they belong to.
    @ObservationIgnored
    private var typedFind: (run: Int, key: Data)?
    /// What the selected rows hold and which actions they offer, as core
    /// last said.
    public private(set) var summary = BridgeSelectionSummary(
        count: 0,
        single: nil,
        offers: []
    )
    /// The pane `summary` calls for. A move from one folder to another
    /// leaves it, so no view that reads it runs for the move.
    public private(set) var pane = ImportSelectionPane.nothing
    /// What runs over the selection, nil while nothing does.
    public private(set) var running: RunningSelectionAction?
    /// The last run's task, which `cancel` cancels.
    @ObservationIgnored
    private var task: Task<Void, Never>?
    @ObservationIgnored
    private let operations: ImportSelectionOperations
    /// The read of what the selected rows hold, which takes the keys.
    @ObservationIgnored
    private var query: ImportSelectionQuery?
    /// The read of the keys a Shift-click or Select All adds, while core
    /// reads them. The person's next change to the selection cancels it.
    @ObservationIgnored
    private let keysRead = CancellableTaskSlot()
    /// The request of the list the sidebar shows, which each read of rows
    /// takes; nil until the sidebar shows its first list.
    @ObservationIgnored
    private(set) var request: BridgeImportListRequest?
    /// Where a failure to read keys, or to tell the read the keys, goes.
    @ObservationIgnored
    private let onError: @MainActor (any Error) -> Void
    /// Counts the key reads as commands until they end.
    @ObservationIgnored
    private let unanswered: UnansweredCount?

    init(
        operations: ImportSelectionOperations,
        unanswered: UnansweredCount? = nil,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        self.operations = operations
        self.unanswered = unanswered
        self.onError = onError
    }

    public var isRunning: Bool { running != nil }

    /// Read what the selected rows hold through `query`, which starts with
    /// no row selected and takes the rows selected now. A list read again
    /// after a failed read brings a new one.
    func attach(_ query: ImportSelectionQuery?) {
        self.query = query
        if !keys.isEmpty { sendKeys() }
    }

    /// Take `request` as the list the sidebar shows: the reads and actions
    /// that follow take it.
    func show(_ request: BridgeImportListRequest) {
        self.request = request
    }

    /// The request of the list the sidebar shows. Before the sidebar shows a
    /// list there are no rows to act on, so a read or an action fails.
    private func shownRequest() throws -> BridgeImportListRequest {
        guard let request else { throw ImportSelectionError.noList }
        return request
    }

    /// Take core's latest summary.
    func apply(_ summary: BridgeSelectionSummary) {
        guard summary != self.summary else { return }
        self.summary = summary
        let next = ImportSelectionPane(summary)
        if next != pane {
            pane = next
        }
    }

    /// Make `keys` the selection, picked alone when they are one release.
    public func select(_ keys: Set<Data>) {
        change(
            to: keys,
            picked: Picked.after(
                .click(pressed: nil, selected: keys),
                from: nil
            )
        )
    }

    /// Make `keys` the selection and `picked` what the keys and gestures move
    /// from. A read for a Shift-click or Select All that core has not
    /// answered yet stops, because the newer choice replaces it.
    private func change(to keys: Set<Data>, picked: Picked<Data>?) {
        keysRead.cancel()
        self.picked = picked
        replace(keys)
    }

    /// Make `edit`, the change a click made, to the keys the selection holds
    /// now, and move next from what `pick` picks. Core reads the rows a
    /// Shift-click adds in the list the screen shows.
    func edit(
        _ edit: ImportListSelectionRequest.Edit,
        pick: Pick<Data>
    ) {
        let next = Picked.after(pick, from: picked)
        switch edit {
        case .only(let keys):
            change(to: keys, picked: next)
        case .adjust(let add, let remove, let range):
            change(to: keys.union(add).subtracting(remove), picked: next)
            guard let range else { return }
            readKeys(adding: true) { operations, request in
                try await operations.keysBetween(request, range.from, range.to)
            }
        }
    }

    /// Select every row the list shows, whether or not its page has loaded,
    /// once core reads their keys.
    public func selectAll() {
        readKeys(adding: false) { operations, request in
            try await operations.allKeys(request)
        }
    }

    /// Read keys from core with `read`, and add them to the selection or
    /// make them the selection. A change to the selection before core
    /// answers cancels the read, and the answer then changes nothing.
    private func readKeys(
        adding: Bool,
        _ read:
            @escaping @Sendable (
                ImportSelectionOperations, BridgeImportListRequest
            ) async throws -> [Data]
    ) {
        let operations = operations
        let request: BridgeImportListRequest
        do {
            request = try shownRequest()
        }
        catch {
            onError(error)
            return
        }
        // The read counts as a command until its answer is applied, so a
        // test's settle waits for it.
        keysRead.replace(
            "Selection keys read",
            counting: unanswered,
            work: { try await read(operations, request) },
            onSuccess: { [weak self] found in
                guard let self else { return }
                if adding {
                    replace(keys.union(found))
                }
                else {
                    picked = nil
                    replace(Set(found))
                }
            },
            onError: { [weak self] in self?.onError($0) }
        )
    }

    private func replace(_ keys: Set<Data>) {
        guard keys != self.keys else { return }
        self.keys = keys
        sendKeys()
    }

    /// Tell the read of what the selected rows hold which rows those are.
    private func sendKeys() {
        do {
            try query?.setSelected(keys.inByteOrder)
        }
        catch {
            onError(error)
        }
    }

    /// Take `left` out of the selection.
    func remove(_ left: [Data]) {
        guard !left.isEmpty else { return }
        change(to: keys.subtracting(left), picked: picked?.removing(left))
    }

    public func sourceFolders() async throws -> [Data] {
        try await operations.sourceFolders(try shownRequest(), keys.inByteOrder)
    }

    /// Read every folder of `chosen` the list shows as one release, and
    /// select it. `chosen` is what was selected when the person asked, who
    /// may select other rows before core is asked.
    func combine(_ chosen: Set<Data>) async throws -> Data {
        let key = try await operations.combine(
            try shownRequest(),
            chosen.inByteOrder
        )
        select([key])
        return key
    }

    /// Read the release at `key` as the releases it is made of, and select
    /// them.
    public func separate(_ key: Data) async throws {
        let separated = try await operations.separate(
            try shownRequest(),
            [key]
        )
        select(Set(separated))
    }

    /// Run `action` over every row selected now that the list shows and that
    /// offers it, in the order the list shows them. `around` gets the keys of
    /// those rows and `run`, which asks core for the action and answers with
    /// the keys of the rows it failed on. `around` calls `run` when the
    /// action may start, and not at all otherwise. Once the action ends, the
    /// app shows one error that lists every row it failed on.
    @discardableResult
    public func start(
        _ action: BridgeCandidateAction,
        uiStore: UiStore,
        around:
            @escaping @MainActor (
                Set<Data>, @escaping @MainActor () async -> Set<Data>
            ) async -> Void
    ) -> Task<Void, Never>? {
        let progress = operations.progressStream()
        return run(.overRows(action, progress: progress.only)) {
            [self] chosen in
            await around(chosen) {
                guard !Task.isCancelled else { return [] }
                return await self.perform(
                    action,
                    on: chosen,
                    progress: progress,
                    uiStore: uiStore
                )
            }
        }
    }

    /// Run a combination of every row selected now. `around` gets their
    /// keys, and combines them with `combine` when the combination may start.
    public func startCombination(
        around: @escaping @MainActor (Set<Data>) async -> Void
    ) {
        _ = run(.combination, around)
    }

    /// Run `work` over the rows selected now as `starting`, which runs until
    /// `work` returns. While something runs, start nothing and answer nil.
    private func run(
        _ starting: RunningSelectionAction,
        _ work: @escaping @MainActor (Set<Data>) async -> Void
    ) -> Task<Void, Never>? {
        guard !isRunning else { return nil }
        // The person may select other rows while `work` waits.
        let chosen = keys
        running = starting
        task = UnansweredCommand.task(counting: unanswered) { [self] in
            defer { running = nil }
            await work(chosen)
        }
        return task
    }

    public func cancel() { task?.cancel() }

    /// Ask core for `action` over the rows of `chosen`, and answer with the
    /// keys of the rows it failed on: every one when the call itself fails,
    /// and none when it is cancelled. Core's progress goes to `progress`.
    private func perform(
        _ action: BridgeCandidateAction,
        on chosen: Set<Data>,
        progress: LatestStream<BridgeSelectionActionProgress>,
        uiStore: UiStore
    ) async -> Set<Data> {
        let failures: [BridgeSelectionActionFailure]
        do {
            failures = try await operations.run(
                try shownRequest(),
                action,
                chosen.inByteOrder,
                progress
            )
        }
        catch is CancellationError { return [] }
        catch {
            uiStore.showError(error)
            return chosen
        }
        let failed = Set(failures.map(\.candidateKey))
        let reported = failures.compactMap { failure -> DisplayError? in
            let key = bridgeCandidateKeyText(candidateKey: failure.candidateKey)
            let what = "\(String(describing: action)) failed for \(key)"
            return importSelectionLogger.failure(what, failure.error)?
                .addingContext(failure.name)
        }
        if let joined = DisplayError.joining(reported) {
            uiStore.showError(joined)
        }
        return failed
    }
}

// MARK: - Arrow keys

extension ImportSelection {
    /// Move the selection as the arrow `press` says, with `top` the position
    /// of the row at the top of the view, and answer with the release it
    /// picks. Core says which release that is, and with Shift which rows lie
    /// between the release picked last without Shift and it and which release
    /// the press leaves. Answers nil, with the selection as it was, when core
    /// answers no release, the read fails, or the press is cancelled.
    public func press(
        _ press: ArrowPress,
        top: Int
    ) async -> BridgeImportListRelease? {
        let from = picked.map { [$0.cursor] } ?? keys.inByteOrder
        guard press.extend else {
            let release = await answer(
                cancelled: "an arrow press was cancelled"
            ) { request in
                try await operations.releaseBeside(
                    request,
                    from,
                    UInt64(top),
                    !press.down
                )
            }
            guard let release else { return nil }
            select([release.candidateKey])
            return release
        }
        let extended = await answer(cancelled: "an arrow press was cancelled") {
            request in
            try await operations.extendBeside(
                request,
                from,
                picked?.anchor,
                UInt64(top),
                !press.down
            )
        }
        guard let extended else { return nil }
        extend(with: extended)
        return extended.release
    }

    /// The number of the run of typing that `text`, the letters AppKit hands
    /// over, belongs to. AppKit adds each letter to the ones before it until
    /// the person pauses, and then starts the letters again. Ask as the letters
    /// arrive, not as their search starts: a newer press replaces one that
    /// waits, so no search may see a run's first letter.
    public func typingRun(of text: String) -> Int {
        let added =
            text.count > typed.text.count && text.hasPrefix(typed.text)
        typed = (text, added ? typed.run : typed.run + 1)
        return typed.run
    }

    /// Select the release the typed letters `text` of the run `run` name, and
    /// answer with it. The search starts below the first selected release. When
    /// letters of the same run selected that release, the search starts at it,
    /// so it stays while its name still starts with the letters. Answers nil,
    /// with the selection as it was, when the letters name no release, the read
    /// fails, or the press is cancelled.
    public func selectTyped(
        _ text: String,
        run: Int
    ) async -> BridgeImportListRelease? {
        let keepsSelected =
            typedFind.map { $0.run == run && keys == [$0.key] } ?? false
        let release = await answer(cancelled: "a typed search was cancelled") {
            request in
            try await operations.releaseTyped(
                request,
                keys.inByteOrder,
                text,
                keepsSelected
            )
        }
        guard let release else { return nil }
        select([release.candidateKey])
        typedFind = (run, release.candidateKey)
        return release
    }

    /// What core answers a key press that `read` asks it about, in the list the
    /// sidebar shows. Nil when core names no release, the read fails, or the
    /// press is cancelled, which the log says as `cancelled`.
    private func answer<Answer>(
        cancelled: String,
        _ read: (BridgeImportListRequest) async throws -> Answer?
    ) async -> Answer? {
        do {
            let answer = try await read(try shownRequest())
            try Task.checkCancellation()
            return answer
        }
        catch is CancellationError {
            importSelectionLogger.debug(cancelled)
            return nil
        }
        catch {
            // A press that was dropped says nothing.
            if Task.isCancelled {
                importSelectionLogger.failure(
                    "\(cancelled), and its read failed",
                    error
                )
            }
            else {
                onError(error)
            }
            return nil
        }
    }

    /// Make the change core says a Shift press of an arrow key makes.
    private func extend(with extended: BridgeImportListExtension) {
        let made = Picked.afterShiftArrow(
            to: extended.release.candidateKey,
            adding: extended.range,
            removing: extended.left,
            from: keys,
            picked: picked
        )
        change(to: made.ids, picked: made.picked)
    }
}

/// The selection was read or acted on before the sidebar showed a list.
enum ImportSelectionError: Error {
    case noList
}

extension Set<Data> {
    /// The keys in the order of their bytes, so core always gets the same
    /// keys in one order.
    public var inByteOrder: [Data] {
        sorted { $0.lexicographicallyPrecedes($1) }
    }
}
