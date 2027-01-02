import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("BootstrapCodeForm")

/// What a code screen's primary action runs: a restore from a saved or entered
/// restore code, or a join by invitation.
public enum BootstrapAttempt {
    case restoreSaved(SavedRestoreCode)
    /// A restore from a typed or scanned code. A code the person's own
    /// device showed holds their S3 key, as `metadata` says.
    case restore(code: String, metadata: BridgeCodeMetadata)
    /// A join from an invite's code. It starts once the person has typed
    /// their name, which the join's request carries.
    case join(code: String, invite: BridgeInviteInfo)
    /// A join this device has under way, continued after bae restarted.
    case resume(BridgeUnfinishedJoin, invite: BridgeInviteInfo)
    /// Adding this device from a pairing code another of the person's
    /// devices shows. The QR code carries an S3 key; the code to type does
    /// not, as `metadata` says.
    case pair(code: String, metadata: BridgeCodeMetadata)

    /// Whether this restore needs the person's S3 key typed in: an S3 library
    /// whose key isn't saved beside the code and isn't in the code.
    public var needsS3Key: Bool {
        switch self {
        case .restoreSaved(let saved):
            return saved.info.s3Key == .typed
        case .restore(_, let metadata), .pair(_, let metadata):
            return metadata.s3Key == .typed
        case .join, .resume:
            return false
        }
    }

    /// The invite a join runs from; nil for a restore.
    public var invite: BridgeInviteInfo? {
        switch self {
        case .join(_, let invite), .resume(_, let invite): invite
        case .restoreSaved, .restore, .pair: nil
        }
    }

    /// Whether this attempt runs on a join's control: a join or a pairing,
    /// which Cancel stops through core and which checks often while its
    /// waiting screen shows.
    var usesJoinControl: Bool {
        switch self {
        case .join, .resume, .pair: true
        case .restoreSaved, .restore: false
        }
    }
}

/// Where an invite's code goes once it reads.
enum InviteRouting {
    /// No invite code has read.
    case unread
    /// Looking for a join this device has under way for its library.
    case checking
    /// This device has a join under way for the invite's library: it
    /// goes on with that join, which asks no name (coven refuses a
    /// second, different one).
    case resumes(BridgeUnfinishedJoin)
    /// No join is under way: the person gives their name first.
    case asksName
}

/// Why a code screen has not reached the computer that keeps the code's
/// library.
public enum ComputerUnreached: Equatable, Sendable {
    /// No address of it answered.
    case noAnswer
    /// The system refuses bae the local network, where the computer may be.
    case localNetworkOff
}

/// One restore or join screen's state: the code typed, pasted or scanned (or
/// the saved one it opened with), what that code decodes to, the S3 key a
/// restore needs, and the running attempt. An invite asks the person's name
/// before it joins, unless a join for its library is under way here; a scanned
/// restore code starts as soon as it holds all it needs, and a typed one waits
/// for the primary action. The apps' code screens render it
/// and call its actions.
@MainActor
@Observable
public final class BootstrapCodeForm {
    public enum Entry {
        /// A restore from a code saved in iCloud Keychain.
        case restoreSaved(BridgeSavedRestoreCode)
        /// A code the person types, pastes or scans: an invite joins, and a
        /// restore code adds this device.
        case code
        /// A join this device has under way when bae starts, continued at
        /// once.
        case resume(BridgeUnfinishedJoin)
        /// A restore over this device's copy of a library, with the person's
        /// current restore code, after another of their devices replaced
        /// their keys. Core refuses any other code. The screen says `warning`,
        /// what the restore does to this device's copy.
        case restoreOver(libraryId: String, warning: BridgeMessage)
        /// A restore of this device's copy that stopped partway, which core
        /// finishes from what it kept as the app opens the library. Once that
        /// stopped, the person's current restore code finishes it, signing in
        /// again when the kept sign-in is refused. Core refuses any other
        /// code.
        case finishRestore(RestoreFinishing)
        /// A restore onto this device that stopped after it recorded itself,
        /// finished at once from what core kept, with no code. The person's
        /// restore code finishes it too.
        case resumeRestore(BridgeUnfinishedRestore)
    }

    public let entry: Entry
    /// The saved code a restore opened with, read once.
    public let saved: SavedRestoreCode?
    /// The code as the field shows it, in groups of four.
    public private(set) var codeInput = ""
    /// The entered code's kind and metadata, or nil while the field is empty.
    private var decoded: Result<BridgeCodeInfo, Error>?
    public var accessKey = ""
    public var secretKey = ""
    /// The name the person types for a join, on the step that follows an
    /// invite's code.
    public var joinName = ""
    /// What reading an invite's code led to, which only a join needs.
    private var inviteRouting = InviteRouting.unread
    /// Whether the join's waiting screen shows, which each join's control is
    /// told as it starts and whenever this changes.
    public private(set) var waitingScreenShown = false
    /// The invite of a join that ended without letting this device in, until
    /// the person acknowledges it.
    private var ended: BridgeInviteInfo?
    /// Whether a pairing ended without letting this device in, until the
    /// person acknowledges it.
    private var pairingEnded = false
    /// The running attempt, which reports its progress.
    private var bootstrap: LibraryBootstrap?
    /// Whether the form's own attempt runs.
    private var attemptRuns = false
    private var failure: AttemptFailure?
    /// Whether the system lets bae use the local network, followed while the
    /// screen shows.
    private let localNetwork: LocalNetworkAccess

    @ObservationIgnored
    private var task: Task<Void, Never>?
    private let routing = CancellableTaskSlot()
    /// Where each call a press or a typed code makes counts.
    @ObservationIgnored
    private let unanswered: UnansweredCount?
    @ObservationIgnored
    private let decoder: (String) throws -> BridgeCodeInfo
    @ObservationIgnored
    private let makeBootstrap: @MainActor () -> LibraryBootstrap
    /// The join or restore to go on with for a library, if any.
    @ObservationIgnored
    private let unfinishedSetup:
        @Sendable (_ libraryId: String?) async throws -> BridgeUnfinishedSetup?
    /// The join this device has under way for a library, if any.
    @ObservationIgnored
    private let unfinishedJoinFor:
        @Sendable (_ libraryId: String) async throws -> BridgeUnfinishedJoin?
    @ObservationIgnored
    private let onLibraryReady: @MainActor (OpenedLibrary, BridgeError?) -> Void
    /// Where the form reports a setup that left no call to go on with.
    @ObservationIgnored
    private let bugReporter: BugReports

    /// `decodeCode` reads what an entered code is. `onLibraryReady` receives
    /// the restored or joined library's open store, with the error a partly
    /// finished restore or join reported.
    public init(
        entry: Entry,
        decodeCode: @escaping (String) throws -> BridgeCodeInfo,
        makeBootstrap: @escaping @MainActor () -> LibraryBootstrap,
        unfinishedSetup:
            @escaping @Sendable (_ libraryId: String?) async throws
            -> BridgeUnfinishedSetup?,
        unfinishedJoinFor:
            @escaping @Sendable (_ libraryId: String) async throws
            -> BridgeUnfinishedJoin?,
        localNetwork: LocalNetworkAccess,
        bugReporter: BugReports,
        unanswered: UnansweredCount? = nil,
        onLibraryReady:
            @escaping @MainActor (OpenedLibrary, BridgeError?) -> Void
    ) {
        self.localNetwork = localNetwork
        self.unanswered = unanswered
        self.unfinishedJoinFor = unfinishedJoinFor
        self.entry = entry
        decoder = decodeCode
        self.makeBootstrap = makeBootstrap
        self.unfinishedSetup = unfinishedSetup
        self.onLibraryReady = onLibraryReady
        self.bugReporter = bugReporter
        if case .restoreSaved(let code) = entry {
            saved = SavedRestoreCode(code: code)
        }
        else {
            saved = nil
        }
    }

    /// The finishing that the app runs as it opens the library, when the form
    /// shows one.
    private var finishing: RestoreFinishing? {
        if case .finishRestore(let finishing) = entry {
            finishing
        }
        else {
            nil
        }
    }

    /// Whether the form's attempt, or the finishing it shows, runs.
    public var isRunning: Bool {
        attemptRuns || finishing?.isRunning == true
    }

    /// Why the last attempt or finishing stopped.
    private var stopped: AttemptFailure? { failure ?? finishing?.failure }

    /// Why the last attempt failed, or what was wrong with reading the code's
    /// invite.
    public var error: DisplayError? { stopped?.shown }

    /// Why the computer that keeps the library is not reached: while an attempt
    /// that goes on trying gets no answer, and after one that stopped for it.
    public var unreached: ComputerUnreached? {
        stopped?.computerAway ?? bootstrap?.computerAway
            ?? finishing?.state?.unanswered ?? false
            ? whyUnreached : nil
    }

    /// Why the last attempt stopped without reaching the computer that keeps
    /// the library. A view that shows no running attempt reads it rather than
    /// `unreached`, which would run the view again at each state of an attempt.
    public var stoppedUnreached: ComputerUnreached? {
        stopped?.computerAway == true ? whyUnreached : nil
    }

    private var whyUnreached: ComputerUnreached {
        localNetwork.refused ? .localNetworkOff : .noAnswer
    }

    /// What the running attempt is doing, nil once it finished.
    public var status: BridgeBootstrapStatus? {
        if let finishing, finishing.isRunning {
            return finishing.state?.status ?? .connecting
        }
        return bootstrap?.status
    }

    /// The steps of the open the running attempt runs, if it opens this
    /// device's own copy.
    public var openSteps: LatestSource<BridgeOpenProgress>? {
        bootstrap?.openSteps
    }

    /// The counted step the running attempt runs, opening or loading.
    public var steps: LatestSource<BridgeBootstrapStep>? {
        finishing?.steps ?? bootstrap?.steps
    }

    public var attempt: BootstrapAttempt? {
        if let saved { return .restoreSaved(saved) }
        // The join under way, until the person enters a code of their own.
        if case .resume(let join) = entry, decoded == nil {
            return .resume(join, invite: join.info())
        }
        guard case .success(let info) = decoded else { return nil }
        let code = codeAsEntered(text: codeInput)
        return switch (info, entry) {
        case (.restore(let metadata), _):
            .restore(code: code, metadata: metadata)
        // Restoring over this device's copy takes no pairing; core says so.
        case (.pairing(let metadata), .restoreOver),
            (.pairing(let metadata), .finishRestore):
            .restore(code: code, metadata: metadata)
        case (.pairing(let metadata), _):
            .pair(code: code, metadata: metadata)
        // Restoring over this device's copy takes no invite; core says so.
        case (.invite(let invite), .restoreOver),
            (.invite(let invite), .finishRestore):
            .restore(code: code, metadata: invite.metadata)
        case (.invite(let invite), _):
            if case .resumes(let join) = inviteRouting {
                .resume(join, invite: invite)
            }
            else {
                .join(code: code, invite: invite)
            }
        }
    }

    /// Whether Cancel can stop the running attempt: core decides, and says so
    /// with each state of the attempt.
    public var cancellable: Bool {
        if let finishing, finishing.isRunning {
            return finishing.state?.cancellable ?? false
        }
        guard attemptRuns, let bootstrap else { return false }
        return bootstrap.cancellable
    }

    /// Why the entered code doesn't decode, or nil.
    public var decodeError: DisplayError? {
        guard case .failure(let error) = decoded else { return nil }
        return DisplayError(error)
    }

    public var ready: Bool {
        guard let attempt, !isRunning else { return false }
        if case .join = attempt { return canJoin }
        if attempt.needsS3Key && (accessKey.isEmpty || secretKey.isEmpty) {
            return false
        }
        return true
    }

    /// Whether the primary action can run: the attempt has what it needs, or
    /// a code is typed that it would read first.
    public var canContinue: Bool {
        if attempt != nil { return ready }
        return !isRunning
            && !codeAsEntered(text: codeInput).isEmpty
    }

    /// The primary action of a screen that reads the typed code only when the
    /// person chooses it: start the attempt, or read the code first, which
    /// starts it unless it still needs the S3 key.
    public func submit() {
        if attempt != nil {
            start()
        }
        else {
            acceptCode(codeInput)
        }
    }

    /// Take `text`, a scanned QR code or a code the person chose Continue on,
    /// and go on at once: an invite joins, and a restore starts, unless it
    /// is an S3 code without the key, which waits for the key. A code from
    /// the person's own device holds their S3 key.
    public func acceptCode(_ text: String) {
        codeInput = codeInGroups(text: text)
        decodeCode()
        if ready { start() }
    }

    /// The person chose Continue on the code they typed: go on with it as
    /// `acceptCode` does.
    public func continueWithTypedCode() {
        acceptCode(codeInput)
    }

    /// The person typed or pasted `text` into the code field: it shows in
    /// groups of four, and what the last reading made of the old text is
    /// dropped.
    public func edit(code text: String) {
        guard text != codeInput else { return }
        codeInput = codeInGroups(text: text)
        clearReading()
    }

    /// Show the diagnostic of a bug that the screen's or the form's own code
    /// hit.
    public func show(bug: BridgeError) {
        failure = DisplayError(bug).map { AttemptFailure(shown: $0) }
    }

    /// Forget what the entered code read as: the text changed, or the person
    /// went back from the S3 key to the code.
    public func clearReading() {
        decoded = nil
        clearFailure()
        routing.cancel()
        inviteRouting = .unread
    }

    private func clearFailure() {
        failure = nil
        finishing?.dismissFailure()
    }

    /// The S3 key sheet closed. While the restore still asks for the key,
    /// forget what the code read as. The sheet's Cancel forgets it before the
    /// sheet closes, and then this changes nothing.
    public func closeS3KeyRequest() {
        if attempt?.needsS3Key == true { clearReading() }
    }

    /// Read what the entered code is. Called whenever the code changes.
    public func decodeCode() {
        clearFailure()
        let code = codeAsEntered(text: codeInput)
        guard !code.isEmpty else {
            decoded = nil
            return
        }
        decoded = Result { try decoder(code) }
        // An invite goes on with a join under way for its library, else
        // asks the person's name.
        inviteRouting = .unread
        if case .join(_, let invite) = attempt, !isRunning {
            routeInvite(invite)
        }
    }

    /// Start what this screen opened to do at once: a join this device has
    /// under way, or a restore onto this device that stopped after it recorded
    /// itself. The screen calls it as it appears.
    public func begin() {
        localNetwork.follow()
        guard !isRunning else { return }
        switch entry {
        case .resume:
            start()
        case .resumeRestore(let restore):
            launch { bootstrap in
                try await bootstrap.resumeRestore(restore)
            }
        case .restoreSaved, .code, .restoreOver, .finishRestore:
            break
        }
    }

    public func start() {
        guard let attempt, !isRunning else {
            preconditionFailure("the primary action needs a decoded code")
        }
        let credentials: BridgeS3Credentials? =
            attempt.needsS3Key
            ? BridgeS3Credentials(
                accessKeyId: accessKey,
                secretAccessKey: secretKey
            ) : nil
        launch { bootstrap in
            try await self.run(attempt, on: bootstrap, credentials: credentials)
        }
    }

    /// Run the attempt that failed again: the code's, or what the screen opened
    /// to do.
    public func tryAgain() {
        if attempt == nil {
            if let finishing {
                finishing.openAgain()
            }
            else {
                begin()
            }
        }
        else {
            start()
        }
    }

    /// Stop the running attempt while `cancellable`; its screen stays as it
    /// was.
    public func cancel() {
        if let finishing, finishing.isRunning {
            finishing.cancel()
        }
        else if attempt?.usesJoinControl == true {
            bootstrap?.cancel()
        }
        else {
            task?.cancel()
        }
    }

    /// The screen went away: a restore stops, and a join's call is dropped,
    /// which keeps the join for bae's next start.
    public func leave() {
        task?.cancel()
        finishing?.cancel()
        localNetwork.stop()
    }
}

// MARK: - Stage

extension BootstrapCodeForm {
    /// What the person is at, which the apps' code screens show.
    public enum Stage: Equatable {
        /// The code is typed or scanned, or the S3 key its restore needs is.
        case enteringCode
        /// The invite's code read, and the person gives their name to join.
        case askingName(BridgeInviteInfo)
        case running
        /// The join ended without letting this device in.
        case joinEnded(BridgeInviteInfo)
        /// The pairing ended without letting this device in.
        case pairingEnded
    }

    public var stage: Stage {
        if isRunning { return .running }
        if pairingEnded { return .pairingEnded }
        if let ended { return .joinEnded(ended) }
        if let asksName { return .askingName(asksName) }
        return .enteringCode
    }
}

// MARK: - Joining

extension BootstrapCodeForm {
    /// The invite whose code read, when its person still has to give their
    /// name before joining: no join for its library is under way here.
    private var asksName: BridgeInviteInfo? {
        guard case .asksName = inviteRouting,
            case .join(_, let invite) = attempt
        else { return nil }
        return invite
    }

    /// The name as it is sent: without the spaces around it.
    private var trimmedJoinName: String {
        joinName.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    /// Whether Join can run: a name is typed.
    public var canJoin: Bool {
        asksName != nil && !trimmedJoinName.isEmpty
    }

    /// Join as the person who typed `joinName`.
    public func join() {
        guard canJoin, !isRunning else { return }
        start()
    }

    /// Find where an invite whose code read goes: a join this device has
    /// under way for its library, which goes on at once, or else the name
    /// step.
    private func routeInvite(_ invite: BridgeInviteInfo) {
        inviteRouting = .checking
        let library = invite.metadata.libraryId
        let underWay = unfinishedJoinFor
        routing.replace(
            "read of the joins under way",
            counting: unanswered,
            work: { try await underWay(library) },
            onSuccess: { [self] join in
                if let join {
                    inviteRouting = .resumes(join)
                    if !isRunning { start() }
                }
                else {
                    inviteRouting = .asksName
                }
            },
            onError: { [self] error in
                inviteRouting = .unread
                fail("listing the joins under way failed", error)
            }
        )
    }

    /// The person read that the join ended: the ended step goes, and the code
    /// screen is the first one again, with no code in it.
    public func acknowledgeEnd() {
        ended = nil
        pairingEnded = false
        codeInput = ""
        clearReading()
    }

    /// Whether the join's waiting screen shows: while it does, the join
    /// checks for approval every few seconds. Applied to the running join's
    /// control and to each one made after.
    public func setWaitingScreenShown(_ shown: Bool) {
        waitingScreenShown = shown
        bootstrap?.setWaitingScreenShown(shown)
    }
}

// MARK: - Results

extension BootstrapCodeForm {
    /// Run `attempt` on `bootstrap`: a restore from a saved or entered code,
    /// over this device's copy when the entry says so, or a join.
    private func run(
        _ attempt: BootstrapAttempt,
        on bootstrap: LibraryBootstrap,
        credentials: BridgeS3Credentials?
    ) async throws -> BridgeBootstrapResult {
        switch (attempt, entry) {
        case (.restoreSaved(let saved), _):
            try await bootstrap.restore(
                saved: saved.code,
                credentials: credentials
            )
        case (.restore(let code, _), .restoreOver(let libraryId, _)):
            try await bootstrap.restoreReplacing(
                libraryId: libraryId,
                code: code,
                credentials: credentials
            )
        case (.restore(let code, _), .finishRestore(let finishing)):
            try await bootstrap.restoreReplacing(
                libraryId: finishing.libraryId,
                code: code,
                credentials: credentials
            )
        case (.restore(let code, _), _):
            try await bootstrap.restore(code: code, credentials: credentials)
        case (.pair(let code, _), _):
            try await bootstrap.pair(code: code, credentials: credentials)
        case (.join(let code, _), _):
            try await bootstrap.join(code: code, name: trimmedJoinName)
        case (.resume(let join, _), _):
            try await bootstrap.resume(join)
        }
    }

    /// Run `work` on a new attempt, delivering what it produced or showing
    /// why it failed.
    private func launch(
        _ work:
            @escaping @MainActor (LibraryBootstrap) async throws ->
            BridgeBootstrapResult
    ) {
        let bootstrap = newAttempt()
        let invite = attempt?.invite
        let pairing: Bool
        if case .pair = attempt {
            pairing = true
        }
        else {
            pairing = false
        }
        clearFailure()
        attemptRuns = true
        task = UnansweredCommand.task(counting: unanswered) { [self] in
            defer {
                task = nil
                attemptRuns = false
            }
            do {
                let result = try await work(bootstrap)
                // A result that holds an open store is delivered even after a
                // cancel raced it, so the store is opened rather than leaked.
                try await deliver(result, invite: invite, pairing: pairing)
            }
            catch is CancellationError {
                logger.debug("bootstrap cancelled")
            }
            catch {
                fail("bootstrap failed", error)
            }
        }
    }

    /// Log and show that `what` happened, as `error` says.
    private func fail(_ what: String, _ error: any Error) {
        logger.failure(what, error)
        failure = AttemptFailure(error)
    }

    /// A new attempt, the form's running one, told whether the waiting
    /// screen shows.
    private func newAttempt() -> LibraryBootstrap {
        let bootstrap = makeBootstrap()
        bootstrap.setWaitingScreenShown(waitingScreenShown)
        self.bootstrap = bootstrap
        return bootstrap
    }

    /// Go on with the join that a cancel left as its request was sent, a
    /// join of `invite`'s library. With none, the form shows and reports the
    /// bug.
    private func resumeSentJoin(_ invite: BridgeInviteInfo) async throws {
        guard let join = try await unfinishedJoinFor(invite.metadata.libraryId)
        else {
            showBroken("The sent request left no unfinished join")
            return
        }
        try await resume(join)
    }

    /// Go on with the join or restore of `libraryId` that kept this call from
    /// starting, which core picks. With none, the form shows and reports the
    /// bug.
    private func resumeCallUnderWay(libraryId: String) async throws {
        switch try await unfinishedSetup(libraryId) {
        case .join(let join):
            try await resume(join)
        case .restore(let restore):
            try await deliver(
                try await newAttempt().resumeRestore(restore),
                invite: nil,
                pairing: false
            )
        case nil:
            showBroken("The call under way is no unfinished join or restore")
        }
    }

    /// Continue `join` as part of the attempt that found it, whose running
    /// step stays on screen.
    private func resume(_ join: BridgeUnfinishedJoin) async throws {
        try await deliver(
            try await newAttempt().resume(join),
            invite: join.info(),
            pairing: false
        )
    }

    /// Show and report the bug `detail`.
    private func showBroken(_ detail: StaticString) {
        show(
            bug: logger.reportBug(
                operation: "set up a library",
                detail: AppBug(detail),
                to: bugReporter
            )
        )
    }

    /// Show what the attempt came to. `invite` is the join's, and `pairing`
    /// says the attempt was a pairing: only those end without a library.
    private func deliver(
        _ result: BridgeBootstrapResult,
        invite: BridgeInviteInfo?,
        pairing: Bool
    ) async throws {
        // What opening the library starts goes on after the attempt's
        // command.
        switch result {
        case .opened(let library):
            UnansweredCommand.apart { onLibraryReady(library, nil) }
        case .published(let library, let warning):
            UnansweredCommand.apart { onLibraryReady(library, warning) }
        case .declined:
            if pairing {
                pairingEnded = true
            }
            else if let invite {
                ended = invite
            }
            else {
                preconditionFailure(
                    "only a join or a pairing ends without letting it in"
                )
            }
        case .joinRequestSent:
            if let invite {
                try await resumeSentJoin(invite)
            }
            else {
                showBroken("Only an invite's join sends a join request")
            }
        case .callUnderWay(let libraryId):
            try await resumeCallUnderWay(libraryId: libraryId)
        case .savedCodeRemoved:
            guard saved != nil else {
                showBroken("Library setup returned a saved-code result")
                return
            }
            failure = AttemptFailure(
                shown: DisplayError(
                    line: String(
                        localized:
                            "This restore code is no longer saved in iCloud Keychain."
                    )
                )
            )
        }
    }
}
