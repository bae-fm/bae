import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// A host whose restore from a code reports the code it was given, whose
/// finishing of a replacement reports the library and call it was given, and
/// whose finishing of a restore onto this device reports the restore it was
/// given, each then ending as cancelled, or a restore from a code with
/// `restoreAnswer` when a test sets one; no other call is made by these
/// tests. The attempt's setups and openings are the fake host's.
private final class RestoreRecordingHost: FakeBridgeHost, @unchecked Sendable {
    let restoredCodes: AsyncStream<String>
    private let record: AsyncStream<String>.Continuation
    let joinedCodes: AsyncStream<JoinCall>
    private let recordJoin: AsyncStream<JoinCall>.Continuation
    let resumedJoins: AsyncStream<ObjectIdentifier>
    private let recordResumedJoin: AsyncStream<ObjectIdentifier>.Continuation
    let pairedCodes: AsyncStream<PairCall>
    private let recordPair: AsyncStream<PairCall>.Continuation
    /// What a pairing answers, in place of ending as cancelled.
    var pairAnswer: BridgeBootstrapResult?
    let finished: AsyncStream<FinishedReplacement>
    private let recordFinish: AsyncStream<FinishedReplacement>.Continuation
    let resumedRestores: AsyncStream<ObjectIdentifier>
    private let recordResume: AsyncStream<ObjectIdentifier>.Continuation
    /// What a restore from a code answers, in place of ending as cancelled.
    var restoreAnswer: BridgeBootstrapResult?
    /// What a new join, from an invite, answers, in place of ending as cancelled.
    var joinAnswer: BridgeBootstrapResult?
    /// What a resumed join answers, in place of ending as cancelled.
    var resumeAnswer: BridgeBootstrapResult?
    /// What a resumed restore fails with.
    var resumeRestoreError: any Error = CancellationError()
    private(set) var resumedRestoreCount = 0

    init() {
        (restoredCodes, record) = AsyncStream.makeStream(of: String.self)
        (joinedCodes, recordJoin) = AsyncStream.makeStream(of: JoinCall.self)
        (resumedJoins, recordResumedJoin) = AsyncStream.makeStream(
            of: ObjectIdentifier.self
        )
        (pairedCodes, recordPair) = AsyncStream.makeStream(of: PairCall.self)
        (finished, recordFinish) = AsyncStream.makeStream(
            of: FinishedReplacement.self
        )
        (resumedRestores, recordResume) = AsyncStream.makeStream(
            of: ObjectIdentifier.self
        )
        super.init()
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a recording host is made by init()")
    }

    override func restoreFromCode(
        code: String,
        credentials _: BridgeS3Credentials?,
        deviceName _: String,
        setup _: BridgeLibrarySetup,
        cancellation _: BridgeCancellation
    ) async throws -> BridgeBootstrapResult {
        record.yield(code)
        if let restoreAnswer { return restoreAnswer }
        throw CancellationError()
    }

    override func joinWithInvite(
        code: String,
        name: String,
        deviceName _: String,
        setup _: BridgeLibrarySetup,
        control _: BridgeJoinControl
    ) async throws -> BridgeBootstrapResult {
        recordJoin.yield(JoinCall(code: code, name: name))
        if let joinAnswer { return joinAnswer }
        throw CancellationError()
    }

    override func joinWithPairing(
        code: String,
        credentials: BridgeS3Credentials?,
        deviceName _: String,
        setup _: BridgeLibrarySetup,
        control _: BridgeJoinControl
    ) async throws -> BridgeBootstrapResult {
        recordPair.yield(
            PairCall(code: code, accessKeyId: credentials?.accessKeyId)
        )
        if let pairAnswer { return pairAnswer }
        throw CancellationError()
    }

    override func resumeJoin(
        join: BridgeUnfinishedJoin,
        setup _: BridgeLibrarySetup,
        control _: BridgeJoinControl
    ) async throws -> BridgeBootstrapResult {
        recordResumedJoin.yield(ObjectIdentifier(join))
        if let resumeAnswer { return resumeAnswer }
        throw CancellationError()
    }

    override func resumeReplacement(
        libraryId: String,
        by: BridgeReplacedBy,
        setup _: BridgeLibrarySetup,
        cancellation _: BridgeCancellation
    ) async throws -> BridgeBootstrapResult {
        recordFinish.yield(FinishedReplacement(libraryId: libraryId, by: by))
        throw CancellationError()
    }

    override func resumeRestore(
        restore: BridgeUnfinishedRestore,
        setup _: BridgeLibrarySetup,
        cancellation _: BridgeCancellation
    ) async throws -> BridgeBootstrapResult {
        resumedRestoreCount += 1
        recordResume.yield(ObjectIdentifier(restore))
        throw resumeRestoreError
    }
}

/// The code and name a join was given.
private struct JoinCall: Equatable, Sendable {
    let code: String
    let name: String
}

/// The code and S3 access key a pairing was given.
private struct PairCall: Equatable, Sendable {
    let code: String
    let accessKeyId: String?
}

/// The library and call a finishing of a replacement was given.
private struct FinishedReplacement: Equatable, Sendable {
    let libraryId: String
    let by: BridgeReplacedBy
}

@MainActor
@Suite("BootstrapCodeForm")
struct BootstrapCodeFormTests {
    private let host = RestoreRecordingHost()

    private static let code = "CVR1-RESTORECODE"

    /// A restore code for an S3 library, holding the S3 key as the QR code
    /// the person's own device shows does, or not, as the code to type.
    private static func restoreCode(s3Key: BridgeCodeS3Key) -> BridgeCodeInfo {
        .restore(metadata: metadata(s3Key: s3Key))
    }

    private static func metadata(s3Key: BridgeCodeS3Key) -> BridgeCodeMetadata {
        BridgeCodeMetadata(
            libraryId: "library-1",
            memberId: "member-1",
            provider: .s3,
            location: .s3(
                bucket: "music-library",
                region: "us-east-1",
                endpoint: nil,
                profile: nil
            ),
            oauthAccess: nil,
            s3Key: s3Key
        )
    }

    /// An invite from Mara Quill to her library Low Tide Hours.
    private static let inviteInfo = BridgeInviteInfo(
        metadata: metadata(s3Key: .typed),
        libraryName: "Low Tide Hours",
        inviter: "Mara Quill"
    )

    private static let invite: BridgeCodeInfo = .invite(invite: inviteInfo)

    /// A pairing code for an S3 library, whose QR code holds the S3 key and
    /// whose code to type does not.
    private static func pairingCode(s3Key: BridgeCodeS3Key) -> BridgeCodeInfo {
        .pairing(metadata: metadata(s3Key: s3Key))
    }

    private func form(
        reading info: BridgeCodeInfo,
        entry: BootstrapCodeForm.Entry = .code,
        unfinished: BridgeUnfinishedSetup? = nil,
        joinUnderWay: Recorded<BridgeUnfinishedJoin?> = Recorded(nil),
        bugReporter: BugReports = .recording()
    ) -> BootstrapCodeForm {
        let host = host
        return BootstrapCodeForm(
            entry: entry,
            decodeCode: { _ in info },
            makeBootstrap: {
                host.bootstrap(
                    deviceName: "Test Mac",
                    bugReporter: bugReporter
                )
            },
            unfinishedSetup: { $0 == "library-1" ? unfinished : nil },
            // A join under way here is for the invite's library.
            unfinishedJoinFor: {
                $0 == "library-1" ? joinUnderWay.value : nil
            },
            localNetwork: LocalNetworkAccess(refused: false),
            bugReporter: bugReporter,
            onLibraryReady: { _, _ in
                Issue.record("the recording host opens no library")
            }
        )
    }

    @Test("a scanned restore code adds this device at once")
    func scannedCodeStartsTheAdd() async {
        let form = form(reading: Self.restoreCode(s3Key: .held))

        form.acceptCode(Self.code)

        #expect(form.isRunning)
        var codes = host.restoredCodes.makeAsyncIterator()
        #expect(await codes.next() == Self.code)
    }

    @Test("a scanned S3 code without the key waits for the key")
    func scannedCodeWithoutKeyWaits() {
        let form = form(reading: Self.restoreCode(s3Key: .typed))

        form.acceptCode(Self.code)

        #expect(!form.isRunning)
        #expect(form.attempt?.needsS3Key == true)
        #expect(!form.ready)
    }

    @Test("going back from the S3 key forgets the reading and keeps the code")
    func clearingTheReadingKeepsTheCode() {
        let form = form(reading: Self.restoreCode(s3Key: .typed))
        form.acceptCode(Self.code)

        form.clearReading()

        #expect(form.attempt == nil)
        #expect(form.codeInput == codeInGroups(text: Self.code))
    }

    /// Wait for the form's look for a join under way for the invite's
    /// library to end in the name step.
    private func asksName(_ form: BootstrapCodeForm) async throws {
        try await Wait.until { form.stage == .askingName(Self.inviteInfo) }
    }

    @Test("an invite's code goes to the name step and starts nothing")
    func anInvitesCodeAsksTheName() async throws {
        let form = form(reading: Self.invite)

        form.edit(code: Self.code)
        form.decodeCode()
        try await asksName(form)

        guard case .join(let code, let invite) = form.attempt else {
            Issue.record("an invite decodes to a join")
            return
        }
        #expect(code == Self.code)
        #expect(invite.libraryName == "Low Tide Hours")
        #expect(!form.canJoin)
    }

    @Test("Join is off while the name is blank, and sends the trimmed name")
    func joinSendsTheTrimmedName() async throws {
        let form = form(reading: Self.invite)
        form.edit(code: Self.code)
        form.decodeCode()
        try await asksName(form)

        form.joinName = "   "
        #expect(!form.canJoin)
        form.join()
        #expect(!form.isRunning)

        form.joinName = "  Odile Fen \n"
        #expect(form.canJoin)
        form.join()

        var joined = host.joinedCodes.makeAsyncIterator()
        #expect(
            await joined.next() == JoinCall(code: Self.code, name: "Odile Fen")
        )
    }

    @Test("a join under way for the invite's library goes on without a name")
    func aJoinUnderWayAsksNoName() async throws {
        let underWay = BridgeUnfinishedJoin(
            noHandle: BridgeUnfinishedJoin.NoHandle()
        )
        let form = form(
            reading: Self.invite,
            joinUnderWay: Recorded(underWay)
        )

        form.edit(code: Self.code)
        form.decodeCode()

        // The join goes on at once: its resume is the event to wait for, and the
        // call ends as soon as the recording host answers, so the form is
        // not necessarily still running.
        var resumed = host.resumedJoins.makeAsyncIterator()
        #expect(await resumed.next() == ObjectIdentifier(underWay))
        #expect(form.stage != .askingName(Self.inviteInfo))
    }

    @Test("a code typed in groups is passed on without the spaces")
    func groupedCodeIsPassedOnWithoutSpaces() async {
        let form = form(reading: Self.restoreCode(s3Key: .held))

        form.edit(code: "CVR1 REST ORE CODE")
        form.decodeCode()
        form.start()

        var codes = host.restoredCodes.makeAsyncIterator()
        #expect(await codes.next() == Self.code)
    }

    @Test("an empty field cannot continue")
    func emptyFieldCannotContinue() {
        let form = form(reading: Self.restoreCode(s3Key: .held))

        #expect(!form.canContinue)
    }

    @Test("a typed code shows in groups of four")
    func typedCodeShowsInGroups() {
        let form = form(reading: Self.restoreCode(s3Key: .held))

        form.edit(code: Self.code)

        #expect(form.codeInput == "CVR1 REST OREC ODE")
    }

    @Test("a typed restore code waits for Add")
    func typedCodeWaitsForAdd() {
        let form = form(reading: Self.restoreCode(s3Key: .held))

        form.edit(code: Self.code)
        form.decodeCode()

        #expect(!form.isRunning)
        #expect(form.ready)
    }

    /// A restore of this device's copy that stopped partway finishes from
    /// what core kept as soon as its screen appears, with no code.
    @Test("finishing a restore begins at once without a code")
    func finishingARestoreBeginsAtOnce() async {
        let form = form(
            reading: Self.restoreCode(s3Key: .held),
            entry: .finishRestore(libraryId: "library-1")
        )

        form.begin()

        #expect(form.isRunning)
        var finished = host.finished.makeAsyncIterator()
        #expect(
            await finished.next()
                == FinishedReplacement(libraryId: "library-1", by: .restore)
        )
    }
}

/// A restore that stopped partway goes on from what core kept.
extension BootstrapCodeFormTests {
    /// A restore onto this device that stopped after it recorded itself
    /// finishes from what core kept as soon as its screen appears, with no
    /// code.
    @Test("a stopped restore onto this device begins finishing at once")
    func resumingARestoreBeginsAtOnce() async {
        let restore = BridgeUnfinishedRestore(
            noHandle: BridgeUnfinishedRestore.NoHandle()
        )
        let form = form(
            reading: Self.restoreCode(s3Key: .held),
            entry: .resumeRestore(restore)
        )

        form.begin()

        #expect(form.isRunning)
        var resumed = host.resumedRestores.makeAsyncIterator()
        #expect(await resumed.next() == ObjectIdentifier(restore))
    }

    /// The form goes on with the restore that did not reach the library's
    /// computer, and not with another setup that is unfinished.
    @Test("Try again on a resumed restore goes on with the same library")
    func tryingAResumedRestoreAgainGoesOnWithItsLibrary() async throws {
        func unfinished() -> BridgeUnfinishedRestore {
            BridgeUnfinishedRestore(
                noHandle: BridgeUnfinishedRestore.NoHandle()
            )
        }
        host.resumeRestoreError = BridgeError.Diagnostic(
            category: .storage(failure: .computerNotReached),
            detail: "no answer"
        )
        let restore = unfinished()
        let form = form(
            reading: Self.restoreCode(s3Key: .held),
            entry: .resumeRestore(restore),
            unfinished: .restore(restore: unfinished())
        )
        form.begin()
        try await Wait.until { !form.isRunning }
        #expect(form.unreached != nil)

        form.tryAgain()
        try await Wait.until { !form.isRunning }

        var resumed = host.resumedRestores.makeAsyncIterator()
        #expect(await resumed.next() == ObjectIdentifier(restore))
        #expect(await resumed.next() == ObjectIdentifier(restore))
        #expect(host.resumedRestoreCount == 2)
    }

    @Test(
        "a restore refused for another call under way goes on with that call"
    )
    func aRestoreRefusedForACallUnderWayGoesOnWithIt() async {
        let restore = BridgeUnfinishedRestore(
            noHandle: BridgeUnfinishedRestore.NoHandle()
        )
        host.restoreAnswer = .callUnderWay(libraryId: "library-1")
        let form = form(
            reading: Self.restoreCode(s3Key: .held),
            unfinished: .restore(restore: restore)
        )

        form.acceptCode(Self.code)

        var resumed = host.resumedRestores.makeAsyncIterator()
        #expect(await resumed.next() == ObjectIdentifier(restore))
    }
}

/// No request the form makes from a typed or scanned code restores from a
/// saved one.
extension BootstrapCodeFormTests {
    @Test("a saved-code answer to a scanned code is reported as a bug")
    func aSavedCodeAnswerIsReportedAsABug() async throws {
        host.restoreAnswer = .savedCodeRemoved
        let reporter = RecordingBugReporter()
        let form = form(
            reading: Self.restoreCode(s3Key: .held),
            bugReporter: BugReports(reporter)
        )

        form.acceptCode(Self.code)
        try await Wait.until { !form.isRunning }

        #expect(form.error?.isBug == true)
        #expect(reporter.operations == ["set up a library"])
    }
}

/// A sent join request goes on with a join and no other call.
extension BootstrapCodeFormTests {
    @Test("a sent request that left no join resumes no restore")
    func aSentRequestThatLeftNoJoinResumesNoRestore() async throws {
        let restore = BridgeUnfinishedRestore(
            noHandle: BridgeUnfinishedRestore.NoHandle()
        )
        host.joinAnswer = .joinRequestSent
        let reporter = RecordingBugReporter()
        let form = form(
            reading: Self.invite,
            unfinished: .restore(restore: restore),
            bugReporter: BugReports(reporter)
        )
        form.edit(code: Self.code)
        form.decodeCode()
        try await asksName(form)
        form.joinName = "Odile Fen"

        form.join()
        try await Wait.until { !form.isRunning }

        #expect(form.error?.isBug == true)
        #expect(reporter.operations == ["set up a library"])
        #expect(host.resumedRestoreCount == 0)
    }
}

extension BootstrapCodeFormTests {
    @Test("a sent request goes on with the join of the invite's library")
    func aSentRequestGoesOnWithTheJoinOfItsLibrary() async throws {
        let underWay = BridgeUnfinishedJoin(
            noHandle: BridgeUnfinishedJoin.NoHandle()
        )
        let joinUnderWay = Recorded<BridgeUnfinishedJoin?>(nil)
        host.joinAnswer = .joinRequestSent
        let form = form(reading: Self.invite, joinUnderWay: joinUnderWay)
        form.edit(code: Self.code)
        form.decodeCode()
        try await asksName(form)
        // Core lists the join once its request is sent.
        joinUnderWay.change { $0 = underWay }
        form.joinName = "Odile Fen"

        form.join()

        var resumed = host.resumedJoins.makeAsyncIterator()
        #expect(await resumed.next() == ObjectIdentifier(underWay))
    }
}

extension BootstrapCodeFormTests {
    @Test("a join that ends without letting the device in shows the ended step")
    func aDeclinedJoinEnds() async throws {
        host.joinAnswer = .declined
        let form = form(reading: Self.invite)
        form.edit(code: Self.code)
        form.decodeCode()
        try await asksName(form)
        form.joinName = "Odile Fen"

        form.join()
        try await Wait.until { form.stage == .joinEnded(Self.inviteInfo) }

        #expect(form.error == nil)

        form.acknowledgeEnd()

        #expect(form.stage == .enteringCode)
        #expect(form.codeInput.isEmpty)
        #expect(form.attempt == nil)
    }

    @Test("a resumed join that ends shows the ended step with its inviter")
    func aDeclinedResumedJoinEnds() async throws {
        host.resumeAnswer = .declined
        let underWay = BridgeUnfinishedJoin(
            noHandle: BridgeUnfinishedJoin.NoHandle()
        )
        let form = form(
            reading: Self.invite,
            joinUnderWay: Recorded(underWay)
        )

        form.edit(code: Self.code)
        form.decodeCode()
        try await Wait.until { form.stage == .joinEnded(Self.inviteInfo) }
    }
}

/// A pairing code, which adds this device from another of the person's own, is
/// read as a restore code is.
extension BootstrapCodeFormTests {
    @Test("a scanned pairing code asks the other device at once")
    func scannedPairingCodeStartsThePairing() async {
        let form = form(reading: Self.pairingCode(s3Key: .held))

        form.acceptCode(Self.code)

        #expect(form.isRunning)
        var calls = host.pairedCodes.makeAsyncIterator()
        #expect(
            await calls.next() == PairCall(code: Self.code, accessKeyId: nil)
        )
    }

    @Test("a pairing code to type waits for the S3 key, then pairs with it")
    func typedPairingCodeWaitsForTheKey() async {
        let form = form(reading: Self.pairingCode(s3Key: .typed))
        form.acceptCode(Self.code)

        #expect(!form.isRunning)
        #expect(form.attempt?.needsS3Key == true)
        #expect(!form.ready)

        form.accessKey = "key"
        form.secretKey = "secret"
        #expect(form.ready)
        form.start()
        var calls = host.pairedCodes.makeAsyncIterator()
        #expect(
            await calls.next() == PairCall(code: Self.code, accessKeyId: "key")
        )
    }

    @Test("a pairing that ended without this device says so until acknowledged")
    func aPairingThatEndedSaysSo() async throws {
        host.pairAnswer = .declined
        let form = form(reading: Self.pairingCode(s3Key: .held))

        form.acceptCode(Self.code)
        try await Wait.until { form.stage == .pairingEnded }

        form.acknowledgeEnd()
        #expect(form.stage == .enteringCode)
    }
}

extension BootstrapCodeFormTests {
    @Test("a code on the restore screen is read when the person continues")
    func restoreScreenReadsOnContinue() {
        let form = form(
            reading: Self.restoreCode(s3Key: .typed),
            entry: .restoreOver(
                libraryId: "library-1",
                warning: .restoreFromCloudWarning
            )
        )

        form.edit(code: Self.code)

        #expect(form.attempt == nil)
        #expect(form.canContinue)

        form.submit()

        #expect(form.attempt?.needsS3Key == true)
        #expect(!form.canContinue)
    }

    @Test("continuing with a code that does not read says so")
    func continuingWithAnUnreadableCode() {
        let host = host
        let form = BootstrapCodeForm(
            entry: .restoreOver(
                libraryId: "library-1",
                warning: .restoreFromCloudWarning
            ),
            decodeCode: { _ in throw CocoaError(.fileReadCorruptFile) },
            makeBootstrap: {
                host.bootstrap(
                    deviceName: "Test Mac",
                    bugReporter: .recording()
                )
            },
            unfinishedSetup: { _ in nil },
            unfinishedJoinFor: { _ in nil },
            localNetwork: LocalNetworkAccess(refused: false),
            bugReporter: .recording(),
            onLibraryReady: { _, _ in }
        )

        form.edit(code: "half a code")

        #expect(form.decodeError == nil)

        form.submit()

        #expect(form.decodeError != nil)
    }
}

extension BootstrapCodeFormTests {
    @Test("Continue on a resumed join goes on with its library")
    func continueOnAResumedJoinGoesOnWithItsLibrary() async throws {
        let underWay = FakeUnfinishedJoin()
        let form = form(reading: Self.invite, entry: .resume(underWay))
        var resumed = host.resumedJoins.makeAsyncIterator()
        form.begin()
        #expect(await resumed.next() == ObjectIdentifier(underWay))
        try await Wait.until { !form.isRunning }

        form.start()

        #expect(await resumed.next() == ObjectIdentifier(underWay))
    }
}
