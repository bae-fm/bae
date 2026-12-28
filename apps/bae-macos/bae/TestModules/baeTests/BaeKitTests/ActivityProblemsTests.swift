import BaeKit
import BaeKitServices
import Testing

@Suite("ActivityProblems")
struct ActivityProblemsTests {
    @Test("problems list in the panel's order")
    func listedOrder() {
        let problems = ActivityProblems(
            app: [signIn, libraryLoad],
            indicator: indicator(failure: failure),
            error: unread,
            subsonic: .off,
            dismissed: []
        )
        #expect(
            problems.listed == [
                .signInSettings, .libraryLoad, .syncStatusUnread, .syncFailure,
            ]
        )
        #expect(problems.shown == problems.listed)
    }

    @Test("a dismissed problem leaves the shown ones and the rest stay")
    func dismissedLeavesShown() {
        let problems = ActivityProblems(
            app: [signIn, libraryLoad],
            indicator: indicator(failure: failure),
            error: unread,
            subsonic: .off,
            dismissed: [.libraryLoad]
        )
        #expect(problems.listed.count == 4)
        #expect(
            problems.shown == [
                .signInSettings, .syncStatusUnread, .syncFailure,
            ]
        )
    }

    @Test("nothing needs attention once every problem is dismissed")
    func everyProblemDismissed() {
        let problems = ActivityProblems(
            app: [signIn],
            indicator: indicator(failure: failure),
            error: nil,
            subsonic: .off,
            dismissed: [.signInSettings, .syncFailure]
        )
        #expect(!problems.needsAttention)
    }

    @Test("a new kind of problem needs attention after the rest are dismissed")
    func newKindNeedsAttention() {
        let dismissed: Set<ActivityProblemID> = [.signInSettings]
        #expect(
            !ActivityProblems(
                app: [signIn],
                indicator: nil,
                error: nil,
                subsonic: .off,
                dismissed: dismissed
            )
            .needsAttention
        )
        #expect(
            ActivityProblems(
                app: [signIn],
                indicator: nil,
                error: unread,
                subsonic: .off,
                dismissed: dismissed
            )
            .needsAttention
        )
    }

    @Test(
        "the Subsonic server not running is listed last, and dismissing it hides it"
    )
    func subsonicNotRunning() {
        let notRunning = BridgeSubsonicStatus.notRunning(
            causes: [.portTaken],
            tone: .warning
        )
        let problems = ActivityProblems(
            app: [signIn],
            indicator: indicator(failure: failure),
            error: nil,
            subsonic: notRunning,
            dismissed: []
        )
        #expect(
            problems.listed == [
                .signInSettings, .syncFailure, .subsonicNotRunning,
            ]
        )

        let dismissed = ActivityProblems(
            app: [],
            indicator: nil,
            error: nil,
            subsonic: notRunning,
            dismissed: [.subsonicNotRunning]
        )
        #expect(!dismissed.needsAttention)
    }

    @Test("a full disk lists after sync's failure, and dismissing it hides it")
    func fullDisk() {
        var full = indicator(failure: failure)
        full.fullDisk = .Diagnostic(
            category: .diskFull,
            detail: "no space left"
        )
        let notRunning = BridgeSubsonicStatus.notRunning(
            causes: [.portTaken],
            tone: .warning
        )
        let problems = ActivityProblems(
            app: [signIn],
            indicator: full,
            error: nil,
            subsonic: notRunning,
            dismissed: [.fullDisk]
        )
        #expect(
            problems.listed == [
                .signInSettings, .syncFailure, .fullDisk, .subsonicNotRunning,
            ]
        )
        #expect(
            problems.shown == [
                .signInSettings, .syncFailure, .subsonicNotRunning,
            ]
        )
    }

    @Test("a Subsonic server that is off or running lists nothing")
    func subsonicOffOrRunning() {
        for status in [
            BridgeSubsonicStatus.off, .running(addresses: []),
        ] {
            let problems = ActivityProblems(
                app: [],
                indicator: nil,
                error: nil,
                subsonic: status,
                dismissed: []
            )
            #expect(!problems.needsAttention)
        }
    }

    private let failure = BridgeError.Diagnostic(
        category: .internal,
        detail: "dns error"
    )

    private let unread = DisplayError(line: "Couldn't read")

    private var signIn: AppProblem {
        AppProblem(
            id: .signInSettings,
            title: "Sign-in settings",
            advice: nil,
            error: unread
        )
    }

    private var libraryLoad: AppProblem {
        AppProblem(
            id: .libraryLoad,
            title: "Could not open",
            advice: nil,
            error: unread
        )
    }

    private func indicator(failure: BridgeError?) -> BridgeSyncIndicator {
        BridgeSyncIndicator(
            spins: false,
            held: false,
            metadataWaiting: false,
            failure: failure,
            fullDisk: nil
        )
    }
}
