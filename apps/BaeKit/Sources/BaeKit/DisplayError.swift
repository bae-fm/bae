import Foundation

/// A typed core failure that renders to a localized line plus optional opaque
/// detail. `BridgeError` and `BridgeOpenError` satisfy it (they expose
/// `localizedLine`/`shownDetail` in `BridgeError+Localized`), so a
/// `DisplayError` builds from each uniformly.
///
/// Both are optional because core decides them: whether a failure has a line
/// at all (a cancellation has none, and `nil` means show nothing), and whether
/// its detail says anything that line doesn't (`nil` shows the line alone).
public protocol LocalizedFailure {
    var localizedLine: String? { get }
    var shownDetail: String? { get }
    var retryRuledOut: Bool { get }
    /// Whether the failure is a bug of bae's own: core files it under the
    /// internal category, whose line is "Something went wrong."
    var isBug: Bool { get }
}

extension BridgeError: LocalizedFailure {}
extension BridgeOpenError: LocalizedFailure {}

/// A user-facing error ready to render: a localized line plus, for diagnostics,
/// the opaque Rust error chain a notice offers behind Details, to copy (never
/// translated). UI-originated errors (a failed drop, a caught Swift error) are
/// already localized prose and carry no detail; core errors crossing the bridge
/// arrive as typed reasons and render their generic per-category line here.
public struct DisplayError: Equatable, Sendable {
    private static let detailExcerptLength = 400
    private static let detailSummaryLength = 180

    public let line: String
    public let detail: String?
    /// Whether a surface offers Retry on this failure: always, unless core
    /// says making the same call again can't get past it — a damaged
    /// database, a bug, an edit to fix. Prose the UI wrote, and a failure
    /// core keys without saying, have nothing ruling a retry out.
    public let offersRetry: Bool
    /// Whether the failure is a bug of bae's own, which a surface asks the
    /// person to send in a bug report. Prose the UI wrote is never one.
    public let isBug: Bool

    /// The opening portion the Details alert shows. Copy continues to use
    /// `detail`, which retains the complete diagnostic.
    public var detailExcerpt: String? {
        guard let detail else { return nil }
        let excerpt = detail.prefix(Self.detailExcerptLength)
        return excerpt.endIndex == detail.endIndex ? detail : "\(excerpt)…"
    }

    /// The concrete fault as one compact line, for rendering beside `line`.
    ///
    /// `line` names a *category* — "Something went wrong." — so a surface
    /// showing only it tells the user nothing about what failed, and the fault
    /// is reachable only by whoever thinks to open Details or read the log.
    /// This is the first line of the diagnostic, bounded so it fits under a
    /// headline; `detailExcerpt` and `detail` still carry the rest for the
    /// Details alert and the copy button.
    ///
    /// `nil` when there is nothing to say: a keyed failure carries no
    /// diagnostic, a failure whose line core says names the whole fault
    /// carries none to show, and a blank one is not a fault name.
    public var detailSummary: String? {
        guard let detail else { return nil }
        let firstLine = detail.prefix { !$0.isNewline }
            .trimmingCharacters(in: .whitespaces)
        guard !firstLine.isEmpty else { return nil }
        let summary = firstLine.prefix(Self.detailSummaryLength)
        return summary.endIndex == firstLine.endIndex
            ? firstLine : "\(summary)…"
    }

    /// A UI-originated error: prose the UI already localized, with no opaque
    /// detail to offer.
    public init(line: String) {
        self.init(line: line, detail: nil, offersRetry: true, isBug: false)
    }

    /// A failure the UI writes the headline for but core wrote the fault text
    /// of: an event carrying an untranslated diagnostic beside the thing it
    /// happened to. The headline is localized at the call site; `detail` stays
    /// verbatim for Details and the copy button, like any other core
    /// diagnostic.
    public init(line: String, detail: String?) {
        self.init(line: line, detail: detail, offersRetry: true, isBug: false)
    }

    /// What coven waits on: the reason's line, with the error behind it for
    /// Details when coven kept one.
    public init(pending reason: BridgePendingReason) {
        self.init(
            line: localizedCoreString(reason.key),
            detail: reason.detail
        )
    }

    private init(
        line: String,
        detail: String?,
        offersRetry: Bool,
        isBug: Bool
    ) {
        self.line = line
        self.detail = detail
        self.offersRetry = offersRetry
        self.isBug = isBug
    }

    /// The failures of several items as one: each failure's line on a line of
    /// its own, and their details together for "Copy details". `nil` without
    /// a failure.
    public static func joining(_ failures: [DisplayError]) -> DisplayError? {
        guard !failures.isEmpty else { return nil }
        let details = failures.compactMap(\.detail)
        return DisplayError(
            line: failures.map(\.line).joined(separator: "\n"),
            detail: details.isEmpty ? nil : details.joined(separator: "\n\n")
        )
    }

    /// Put the operation or object that failed before the existing localized
    /// line without discarding the opaque diagnostic offered by "Copy details".
    public func addingContext(_ context: String) -> DisplayError {
        DisplayError(
            line: String(localized: "\(context): \(line)"),
            detail: detail,
            offersRetry: offersRetry,
            isBug: isBug
        )
    }

    /// The same failure under a line the caller words around this one —
    /// "Save failed: <line>" — keeping the diagnostic for "Copy details".
    public func rewording(_ reword: (String) -> String) -> DisplayError {
        DisplayError(
            line: reword(line),
            detail: detail,
            offersRetry: offersRetry,
            isBug: isBug
        )
    }

    /// A playback failure, which is not a Swift `Error`, so it cannot reach
    /// `init(_ error:)`. Each playback failure has a line. A diagnostic one shows
    /// as a diagnostic `BridgeError` of its category and detail does.
    public init(_ failure: BridgePlaybackErrorReason) {
        switch failure {
        case .diagnostic(let diagnostic, let detail):
            let category = bridgePlaybackDiagnosticCategory(failure: diagnostic)
            self.init(
                failure: BridgeError.Diagnostic(
                    category: category,
                    detail: detail
                ),
                line: category.localizedLine
            )
        #if os(macOS)
            case .computerNotReached(let computer):
                self.init(
                    line: String(
                        localized:
                            "\(computer) does not answer, and this release is not pinned to this Mac."
                    )
                )
        #else
            case .computerNotReached:
                self.init(
                    line: bridgePlaybackErrorReasonLine(reason: failure)
                        .localizedLine
                )
        #endif
        case .syncDisconnected, .onOtherDevice, .originalMissing,
            .originalUnavailable, .audioOutput:
            self.init(
                line: bridgePlaybackErrorReasonLine(reason: failure)
                    .localizedLine
            )
        }
    }

    /// Any error on its way to a human.
    ///
    /// A failure that crossed the bridge renders core's keyed line and keeps the
    /// opaque detail core says to show beside it, for the copy button. Anything
    /// else is Swift-origin prose and passes through unchanged — which is why a
    /// `catch` can be routed here without first proving what it can throw.
    ///
    /// Route here rather than to `localizedDescription` on the way to a human. A
    /// bridge error's `localizedDescription` is core's line too, but it leaves
    /// out the opaque detail the copy button offers, and for a cancellation
    /// Foundation puts its generic sentence where core says to show nothing.
    ///
    /// Fails for a cancellation: core's, which says the failure has no line to
    /// show, or Swift's own `CancellationError`, which a cancelled `async` bridge
    /// call throws. Any other Swift-origin error has a line: it is prose the UI
    /// wrote.
    public init?(_ error: any Error) {
        if error is CancellationError { return nil }
        guard let failure = error as? LocalizedFailure else {
            self.init(line: error.localizedDescription)
            return
        }
        guard let line = failure.localizedLine else { return nil }
        self.init(failure: failure, line: line)
    }

    /// The receiver and failure line the cast alert shows for its refusal.
    public static func castRefusal(for error: BridgeError) -> (
        receiver: String, error: DisplayError
    )? {
        guard let refusal = error.localizedCastRefusal else { return nil }
        return (
            refusal.receiver, DisplayError(failure: error, line: refusal.line)
        )
    }

    private init(failure: any LocalizedFailure, line: String) {
        self.init(
            line: line,
            detail: failure.shownDetail,
            offersRetry: !failure.retryRuledOut,
            isBug: failure.isBug
        )
    }
}

extension BaeLogger {
    /// What to show of `error`, which this logs at error level as
    /// "`message`: <error>". Nil for an error with no `DisplayError`, such as
    /// a cancellation or a call that the close of its library ended: that is
    /// no failure, and this logs it at debug level.
    ///
    /// A `catch` that logs a failure asks here, so that it logs no error for
    /// what it shows nothing of.
    @discardableResult
    public func failure(_ message: String, _ error: any Error) -> DisplayError?
    {
        guard let shown = displayed(error, of: message) else { return nil }
        self.error("\(message): \(String(reflecting: error))")
        return shown
    }

    /// What to show of `error`. Nil for an error with nothing to show, which
    /// this logs at debug level under `message`.
    func displayed(_ error: any Error, of message: String) -> DisplayError? {
        guard let shown = DisplayError(error) else {
            debug(
                "\(message), with nothing to show: \(String(reflecting: error))"
            )
            return nil
        }
        return shown
    }
}
