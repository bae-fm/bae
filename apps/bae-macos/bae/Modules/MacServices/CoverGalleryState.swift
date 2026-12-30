import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Combine
import OSLog
import SwiftUI

private let logger = Logger.bae("CoverGalleryState")

/// Whose pictures a gallery shows, with the live read that returns them.
public enum CoverGalleryOwner {
    case release(
        id: String,
        open: () -> KeyedDetailQuery<
            BridgeReleaseGallery, GalleryRequest<String>
        >
    )
    case candidate(
        key: Data,
        open: () -> KeyedDetailQuery<BridgeCoverGallery, GalleryRequest<Data>>
    )
}

/// Holds the gallery that core's live query returns for a library release or
/// a candidate, the picture the person focused, and the state of the lookup
/// of the catalogs' pictures. A lookup, or a change to the pictures the
/// gallery can show, writes the library, so the query delivers a new value;
/// focusing another picture is a new request on the same query, which answers
/// with the picture it shows and its place.
@MainActor
@Observable
public final class CoverGalleryState {
    /// Nil until the first gallery arrives or when the owner is gone.
    public private(set) var content: GalleryContent?
    public private(set) var isRefreshing = true
    /// Why the last lookup of the catalogs' pictures failed.
    public private(set) var failure: DisplayError?
    /// Why the live read failed.
    public private(set) var readFailure: DisplayError?
    /// Sends each time the live read fails, also while an earlier failure
    /// still shows.
    public var readFailures: AnyPublisher<Void, Never> {
        failedReads.eraseToAnyPublisher()
    }
    @ObservationIgnored
    private let failedReads = PassthroughSubject<Void, Never>()
    /// The picture the person focused last; none until they focus one, which
    /// core answers with the owner's own cover.
    private var focused: BridgeCoverKey?
    private let owner: CoverGalleryOwner
    private let refreshCovers: () async throws -> Void
    /// Where the lookups count, each from its start.
    private let unanswered: UnansweredCount?
    /// Where a failure goes besides this state, for a screen that has no
    /// notice of its own.
    private let onFailure: ((DisplayError) -> Void)?
    /// Shows the request for the focused picture on the live read while the
    /// gallery is open, and ends the read.
    private var reading: Reading?
    private let refreshTask = CancellableTaskSlot()
    /// How many lookups have started, so that a lookup knows that a newer one
    /// replaced it.
    @ObservationIgnored
    private var lookups = 0

    private struct Reading {
        let show: () -> Void
        let stop: () -> Void
    }

    public init(
        owner: CoverGalleryOwner,
        focus: BridgeCoverKey? = nil,
        onFailure: ((DisplayError) -> Void)? = nil,
        refresh: @escaping () async throws -> Void,
        counting unanswered: UnansweredCount?
    ) {
        self.owner = owner
        focused = focus
        self.onFailure = onFailure
        refreshCovers = refresh
        self.unanswered = unanswered
    }

    /// Follow the owner's gallery, then look the catalogs up again.
    public func open() async {
        if reading == nil { follow() }
        await refresh()
    }

    /// Follow the owner's gallery and look the catalogs up, for a screen that
    /// has no view task to do it in.
    public func start() {
        refreshTask.replace(counting: unanswered) {
            await self.open()
        }
    }

    public func cancel() {
        refreshTask.cancel()
        reading?.stop()
        reading = nil
    }

    /// Show the picture `key` names.
    public func focus(_ key: BridgeCoverKey) {
        guard key != focused else { return }
        focused = key
        reading?.show()
    }

    /// Look the catalogs up again, after a lookup failed.
    public func retry() {
        refreshTask.replace(counting: unanswered) {
            await self.refresh()
        }
    }

    private func follow() {
        switch owner {
        case .release(let id, let open):
            let reader =
                KeyedDetailReader<BridgeReleaseGallery, GalleryRequest<String>>(
                    open: open,
                    onValue: { [weak self] _, gallery in
                        self?.receive(gallery.map(GalleryContent.init))
                    },
                    onError: { [weak self] _, error in self?.fail(read: error) }
                )
            let show = { [weak self] in
                reader.show(GalleryRequest(id, focus: self?.focused))
            }
            show()
            reading = Reading(show: show, stop: { reader.close() })
        case .candidate(let key, let open):
            let reader =
                KeyedDetailReader<BridgeCoverGallery, GalleryRequest<Data>>(
                    open: open,
                    onValue: { [weak self] _, gallery in
                        self?.receive(gallery.map(GalleryContent.init))
                    },
                    onError: { [weak self] _, error in self?.fail(read: error) }
                )
            let show = { [weak self] in
                reader.show(GalleryRequest(key, focus: self?.focused))
            }
            show()
            reading = Reading(show: show, stop: { reader.close() })
        }
    }

    /// Take the gallery core read; none means the owner is gone, which the
    /// person is told.
    private func receive(_ content: GalleryContent?) {
        self.content = content
        if content != nil {
            readFailure = nil
        }
        else {
            report(
                DisplayError(
                    line: String(
                        localized: "This release is no longer in the library."
                    )
                )
            )
        }
    }

    private func fail(read error: any Error) {
        report(logger.failure("the cover gallery's read failed", error))
    }

    private func report(_ failure: DisplayError?) {
        readFailure = failure
        if let failure {
            onFailure?(failure)
            failedReads.send()
        }
    }

    /// What the gallery shows for a lookup of the catalogs' pictures that
    /// failed with `error`, or nil when core has no line for it.
    public static func lookupFailure(_ error: any Error) -> DisplayError? {
        DisplayError(error)?
            .rewording { String(localized: "Failed to load covers: \($0)") }
    }

    private func refresh() async {
        lookups += 1
        let lookup = lookups
        isRefreshing = true
        failure = nil
        do {
            try await UnansweredCommand.run(counting: unanswered) {
                try await refreshCovers()
            }
            try Task.checkCancellation()
        }
        catch is CancellationError { return }
        catch {
            logger.failure("the cover gallery's lookup failed", error)
            // A newer lookup says how it ends. A closed gallery's lookup
            // still says so.
            guard lookup == lookups else { return }
            failure = Self.lookupFailure(error)
            if let failure { onFailure?(failure) }
        }
        isRefreshing = false
    }
}
