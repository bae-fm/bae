import BaeKit
import BaeKitStore
import Combine
import Foundation
import Observation
import os.log

private let logger = Logger.bae("WorkPageReader")

/// What a work's page shows: the work, its parts, the releases that perform
/// it and its recordings, with how many of each the page lists.
public struct WorkPageValue: Equatable, Sendable {
    public let work: BridgeWorkSummary
    public let parts: [BridgeWorkSummary]
    public let releases: [BridgeWorkReleaseSummary]
    public let tracks: [BridgeTrackRow]
    public let sections: BridgeWorkSections

    public init(
        work: BridgeWorkSummary,
        parts: [BridgeWorkSummary],
        releases: [BridgeWorkReleaseSummary],
        tracks: [BridgeTrackRow],
        sections: BridgeWorkSections
    ) {
        self.work = work
        self.parts = parts
        self.releases = releases
        self.tracks = tracks
        self.sections = sections
    }
}

/// A work page's five live reads, which the page shows as one value: the
/// work, its parts, the releases that perform it, its recordings and the
/// sizes of those sections. Each read answers on its own, and the page's
/// state is worked out from the five answers each time one arrives. The state
/// holds a page only while all five answer the work shown now, and keeps that
/// page under the failure of a read that failed or answered no value.
@MainActor
@Observable
public final class WorkPageReader {
    /// What the page shows, once all five reads answered the work; `nil`
    /// before, and while the work is missing.
    public var state: LibraryProjectionState<WorkPageValue> {
        access(keyPath: \.state)
        return projection
    }

    /// The work's title and cover drive the navigation bar.
    public var navigationWork: BridgeWorkSummary? {
        access(keyPath: \.navigationWork)
        return projection.value?.work
    }

    @ObservationIgnored
    private var projection = LibraryProjectionState<WorkPageValue>()

    @ObservationIgnored
    private let library: Library
    /// Where the page reports a bug in its reads' answers.
    @ObservationIgnored
    private let bugReporter: BugReports
    /// Each failed read as it happens, one like the last included, which the
    /// state, unchanged by such a repeat, does not tell apart, and the bug of
    /// answers that lack a part.
    public var readFailures: AnyPublisher<DisplayError, Never> {
        failed.eraseToAnyPublisher()
    }

    @ObservationIgnored
    private let failed = PassthroughSubject<DisplayError, Never>()
    /// The work the reads show now; `nil` before the first `show` and after
    /// `close`.
    @ObservationIgnored
    public private(set) var workId: String?
    /// Each read's last answer, with the work it answered.
    @ObservationIgnored
    private var head: DetailDelivery<BridgeWorkSummary>?
    @ObservationIgnored
    private var parts: DetailDelivery<[BridgeWorkSummary]>?
    @ObservationIgnored
    private var releases: DetailDelivery<[BridgeWorkReleaseSummary]>?
    @ObservationIgnored
    private var tracks: DetailDelivery<[BridgeTrackRow]>?
    @ObservationIgnored
    private var sections: DetailDelivery<BridgeWorkSections>?
    /// Why a read failed, until the next `show` or `retry`.
    @ObservationIgnored
    private var failure: DisplayError?
    /// The bug that was reported for answers that lack a part, while the
    /// reads' answers lack one.
    @ObservationIgnored
    private var missingPart: DisplayError?
    @ObservationIgnored
    private var headReader: DetailReader<BridgeWorkSummary>?
    @ObservationIgnored
    private var partsReader: DetailReader<[BridgeWorkSummary]>?
    @ObservationIgnored
    private var releasesReader: DetailReader<[BridgeWorkReleaseSummary]>?
    @ObservationIgnored
    private var tracksReader: DetailReader<[BridgeTrackRow]>?
    @ObservationIgnored
    private var sectionsReader: DetailReader<BridgeWorkSections>?

    public init(library: Library, bugReporter: BugReports) {
        self.library = library
        self.bugReporter = bugReporter
    }

    /// Show the work `workId`, opening the reads on first use. Another work
    /// moves each read in place. The state keeps the page while the kept
    /// answers answer `workId`, as on a show after `close` of the same work,
    /// and empties otherwise until the reads answer.
    public func show(_ workId: String) {
        let moved = self.workId != workId
        if moved {
            failure = nil
        }
        self.workId = workId
        headReader =
            headReader
            ?? reader(open: library.workPageReads.head) { $0.head = $1 }
        partsReader =
            partsReader
            ?? reader(open: library.workPageReads.parts) { $0.parts = $1 }
        releasesReader =
            releasesReader
            ?? reader(open: library.workPageReads.releases) {
                $0.releases = $1
            }
        tracksReader =
            tracksReader
            ?? reader(open: library.workPageReads.tracks) { $0.tracks = $1 }
        sectionsReader =
            sectionsReader
            ?? reader(open: library.workPageReads.sections) {
                $0.sections = $1
            }
        headReader?.show(workId)
        partsReader?.show(workId)
        releasesReader?.show(workId)
        tracksReader?.show(workId)
        sectionsReader?.show(workId)
        if let next = settledState() {
            publish(next)
        }
        else if moved {
            publish(LibraryProjectionState())
        }
    }

    /// Read the page again on fresh reads, after one failed.
    public func retry() {
        failure = nil
        headReader?.retry()
        partsReader?.retry()
        releasesReader?.retry()
        tracksReader?.retry()
        sectionsReader?.retry()
        refresh()
    }

    /// Stop showing anything and end the reads.
    public func close() {
        headReader?.close()
        partsReader?.close()
        releasesReader?.close()
        tracksReader?.close()
        sectionsReader?.close()
        workId = nil
    }

    /// A reader of one of the page's reads, which keeps each value it
    /// delivers with `keep`.
    private func reader<Value: Sendable>(
        open: @escaping @Sendable () -> DetailQuery<Value>,
        keep:
            @escaping @MainActor (WorkPageReader, DetailDelivery<Value>) -> Void
    ) -> DetailReader<Value> {
        DetailReader(
            open: open,
            onValue: { [weak self] id, value in
                guard let self else { return }
                keep(self, DetailDelivery(id: id, value: value))
                self.refresh()
            },
            onError: { [weak self] _, error in
                logger.error(
                    "a work page read failed: \(String(reflecting: error))"
                )
                guard let self else { return }
                let displayed = DisplayError(error)
                self.failure = displayed
                self.refresh()
                if let displayed { self.failed.send(displayed) }
            }
        )
    }

    /// What the five answers say about the page shown now.
    private enum Answers {
        /// A read has not answered the work shown.
        case waiting
        /// The page, or `nil` when the head says the work is gone.
        case page(WorkPageValue?)
        /// The head gave the work, and another read answered no value for it.
        /// Core gives a value for each work those reads name, so this is a
        /// bug.
        case missingPart
    }

    private func answers() -> Answers {
        guard let workId,
            let head, head.id == workId,
            let parts, parts.id == workId,
            let releases, releases.id == workId,
            let tracks, tracks.id == workId,
            let sections, sections.id == workId
        else { return .waiting }
        guard let work = head.value else { return .page(nil) }
        guard let partsValue = parts.value,
            let releasesValue = releases.value,
            let tracksValue = tracks.value,
            let sectionsValue = sections.value
        else { return .missingPart }
        return .page(
            WorkPageValue(
                work: work,
                parts: partsValue,
                releases: releasesValue,
                tracks: tracksValue,
                sections: sectionsValue
            )
        )
    }

    /// The state the five answers and the failure give, or `nil` while no
    /// read has failed and a read has not answered the work shown. Answers
    /// that lack a part are a bug, whose line goes over the page shown, and
    /// which this reports when the answers start to lack it.
    private func settledState() -> LibraryProjectionState<WorkPageValue>? {
        let answered: WorkPageValue??
        switch answers() {
        case .missingPart:
            return LibraryProjectionState(
                value: projection.value,
                delivered: projection.delivered,
                error: missingPart ?? reportMissingPart()
            )
        case .waiting: answered = nil
        case .page(let page): answered = .some(page)
        }
        missingPart = nil
        return LibraryProjectionState.settled(
            failure: failure,
            answered: answered
        )
    }

    private func reportMissingPart() -> DisplayError? {
        let bug = logger.reportBug(
            operation: "Read a work's page",
            detail: AppBug(
                "A dependent read returned no value for a work",
                localDetail: workId
            ),
            to: bugReporter
        )
        missingPart = DisplayError(bug)
        if let missingPart { failed.send(missingPart) }
        return missingPart
    }

    /// Work out the state from the five answers and the failure.
    private func refresh() {
        if let next = settledState() {
            publish(next)
        }
    }

    /// Make `next` the state. A state equal to the one held, such as a read
    /// that answers again with the page shown, or the empty state of a
    /// reader's first `show`, changes nothing, so the page's views run their
    /// bodies only for a change they show.
    private func publish(_ next: LibraryProjectionState<WorkPageValue>) {
        guard next != projection else { return }
        let previous = projection.value?.work
        let work = next.value?.work
        withMutation(keyPath: \.state) {
            if previous?.title != work?.title
                || previous?.representativeCover != work?.representativeCover
            {
                withMutation(keyPath: \.navigationWork) { projection = next }
            }
            else {
                projection = next
            }
        }
    }
}
