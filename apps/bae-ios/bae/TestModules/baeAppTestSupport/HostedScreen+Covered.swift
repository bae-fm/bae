import FakeCore
import UIKit
import XCTest

@testable import ShotsHarness

/// What the hosted screen showed and read, and what each screen under it did
/// when a push or a full-screen cover hid it (spec 11.8). A screen that is
/// hidden stops its reads, and a screen that Back or a cover's close uncovers
/// reads them again and shows its last content meanwhile.
struct CoveredScreens {
    /// The screens of the navigation stack shown last, then the full-screen
    /// covers over it, the first one at the bottom.
    var stack: [StackScreen] = []
    /// The subscriptions open then.
    var reads: Set<OpenFakeRead> = []
    /// Those reads in the order the app first made each.
    var order: [OpenFakeRead] = []
    /// What the top screen showed then, or nil when nothing read it since
    /// the stack last changed.
    var content: [String]?
    /// Each screen under the top one, by its place in `stack`.
    var covered: [Screen] = []
    /// Whether the test counts the views' work now, during which the harness
    /// reads no screen: a read of the accessibility tree is work of its own.
    var counting = false
    /// What the screen just uncovered showed before its reads answered,
    /// against what it showed when it was covered.
    var uncovered = Uncovered.notCompared

    enum Screen {
        /// A push put this screen and the one above it on the stack at once,
        /// so it never showed and never read.
        case neverShown
        case shown(reads: [RecordedCall], content: [String])
    }

    enum Uncovered {
        case notCompared
        case same
        case changed(uncovered: [String], covered: [String])
    }

    /// One screen of a navigation stack, by the controller that shows it,
    /// which it holds weakly. A screen of a later stack is the same one only
    /// while that controller lives: a new controller, such as the root of
    /// another library's stack, can take the address of a freed one, so an
    /// address alone would match them.
    struct StackScreen {
        private weak var controller: UIViewController?

        init(_ controller: UIViewController) {
            self.controller = controller
        }

        func isSame(as other: StackScreen) -> Bool {
            controller != nil && controller === other.controller
        }
    }

    /// The reads that the app's stores keep open for as long as the library
    /// is open, whatever screen shows.
    static let appWide: Set<String> = [
        "BeforeResetDeletionStream",
        "CastPickerListsNothingSubscription",
        "CastReceiversSubscription",
        "ConfigSubscription",
        "DownloadCountsSubscription",
        "DownloadingMetadataLineSubscription",
        "FastValueStream",
        "MediaControlSubscription",
        "MembersSubscription",
        "MembersViewSubscription",
        "MovingToThisDeviceLineSubscription",
        "PinningLineSubscription",
        "PlaybackTimelineSubscription",
        "PlaybackValuesSubscription",
        "QueueStatusSubscription",
        "RecordedStorageSubscription",
        "SavingSubscription",
        "SyncIndicatorSubscription",
        "SyncStatusSubscription",
        "SyncingSubscription",
        "TrackBufferedStream",
        "TransfersFastValueStream",
        "UpNextSubscription",
        "UploadingLineSubscription",
        "UploadsPausedSubscription",
    ]

    /// The reads of `appWide` that a screen also reads for itself: the first
    /// of each open is the app's, and each later one is a screen's.
    static let alsoReadByScreens: Set<String> = ["DownloadCountsSubscription"]

    /// The reads that a store shares among the screens that follow it, which
    /// stay open across a push from one such screen to another: Settings and
    /// its Storage page both follow what the device keeps.
    static let sharedByScreens: Set<String> = ["DeviceStorageSubscription"]
}

extension HostedScreen {
    /// Records the screen as it shows before an interaction.
    func noteScreen() {
        guard let fake, !covered.counting, !isTransitioning else { return }
        let (stack, top) = shownScreens()
        // A screen that just changed is checked by the next settled wait.
        guard covered.stack.isEmpty || isSame(covered.stack, stack) else { return }
        covered.stack = stack
        // Screens already under the first one the harness sees never showed.
        addNeverShown(upTo: stack.count - 1)
        covered.order = fake.openReads
        covered.reads = Set(covered.order)
        covered.content = content(of: top)
    }

    /// Notes what an uncovered screen shows before the fake hands on the
    /// answers that its reads wait for.
    func noteUncoveredContent() {
        guard case .notCompared = covered.uncovered, !isTransitioning else { return }
        let (stack, top) = shownScreens()
        guard isPop(to: stack),
            case .shown(_, let before) = covered.covered[stack.count - 1]
        else { return }
        let now = content(of: top)
        covered.uncovered =
            now == before ? .same : .changed(uncovered: now, covered: before)
    }

    /// Fails when a screen that a push or a cover hid still reads, or when a
    /// screen that Back or a cover's close uncovered does not read again.
    /// Runs once the app has settled.
    func checkCoveredReads(file: StaticString, line: UInt) {
        guard let fake else { return }
        let (stack, top) = shownScreens()
        let reads = Set(fake.openReads)
        if covered.stack.isEmpty || isSame(stack, covered.stack) {
            covered.stack = stack
            addNeverShown(upTo: stack.count - 1)
            covered.order = fake.openReads
            covered.reads = reads
            return
        }
        let common = zip(stack, covered.stack).prefix { $0.isSame(as: $1) }.count
        if common == covered.stack.count {
            checkPush(to: stack, reads, of: fake.openReads, file: file, line: line)
        }
        else if common == stack.count {
            checkPop(to: stack.count - 1, showing: top, file: file, line: line)
        }
        else if common == 0 {
            // A new stack, such as another library's: no screen of the old
            // one can show again.
            covered.covered = []
            addNeverShown(upTo: stack.count - 1)
        }
        else {
            // Another screen took the place of the top ones. The screens
            // below both stay covered.
            covered.covered = Array(covered.covered.prefix(common))
            addNeverShown(upTo: stack.count - 1)
        }
        covered.stack = stack
        covered.order = fake.openReads
        covered.reads = reads
        covered.content = nil
        covered.uncovered = .notCompared
    }

    private func addNeverShown(upTo count: Int) {
        while covered.covered.count < count {
            covered.covered.append(.neverShown)
        }
    }

    /// Checks that the screen now covered stopped its reads, and keeps what
    /// it read and showed.
    private func checkPush(
        to stack: [CoveredScreens.StackScreen],
        _ reads: Set<OpenFakeRead>,
        of open: [OpenFakeRead],
        file: StaticString,
        line: UInt
    ) {
        let kept = screenReads(covered.reads.intersection(reads), of: open)
            .filter { !CoveredScreens.sharedByScreens.contains($0.name) }
        XCTAssertTrue(
            kept.isEmpty,
            "The covered screen still reads \(kept).",
            file: file,
            line: line
        )
        covered.covered = Array(covered.covered.prefix(covered.stack.count - 1))
        if let content = covered.content {
            covered.covered.append(
                .shown(reads: screenReads(covered.reads, of: covered.order), content: content)
            )
        }
        else {
            XCTFail(
                "The harness did not read the screen before it was covered: "
                    + "call noteScreen before what covers it.",
                file: file,
                line: line
            )
        }
        // The screens between the covered one and the top one never showed.
        addNeverShown(upTo: stack.count - 1)
    }

    /// Checks that the screen uncovered at `depth` reads what it read and
    /// shows what it showed.
    private func checkPop(to depth: Int, showing top: UIView, file: StaticString, line: UInt) {
        guard let fake else { return }
        let screen = covered.covered[depth]
        covered.covered.removeSubrange(depth...)
        guard case .shown(let before, _) = screen else { return }
        let reads = screenReads(Set(fake.openReads), of: fake.openReads)
        var open = reads
        let missing = before.filter { read in
            guard let found = open.firstIndex(of: read) else { return true }
            open.remove(at: found)
            return false
        }
        XCTAssertTrue(
            missing.isEmpty,
            "The uncovered screen does not read \(missing) again; open: \(reads).",
            file: file,
            line: line
        )
        // A change that the covered screen made, such as a setting,
        // shows at once on the uncovered one. Anything else it showed
        // that it does not keep showing, such as a loading state, fails.
        switch covered.uncovered {
        case .same: break
        case .changed(let uncovered, let last):
            XCTAssertEqual(
                uncovered,
                content(of: top),
                "The uncovered screen shows neither its last content \(last) "
                    + "nor what its reads answer.",
                file: file,
                line: line
            )
        case .notCompared:
            XCTFail(
                "The harness did not compare the uncovered screen before its reads answered.",
                file: file,
                line: line
            )
        }
    }

    private func isPop(to stack: [CoveredScreens.StackScreen]) -> Bool {
        stack.count < covered.stack.count
            && isSame(Array(covered.stack.prefix(stack.count)), stack)
    }

    private func isSame(
        _ one: [CoveredScreens.StackScreen],
        _ other: [CoveredScreens.StackScreen]
    ) -> Bool {
        one.count == other.count
            && zip(one, other).allSatisfy { $0.isSame(as: $1) }
    }

    /// The subscriptions of the open reads `reads` that belong to a screen,
    /// in a fixed order. `open` lists every open read in the order the app
    /// first made each.
    private func screenReads(
        _ reads: Set<OpenFakeRead>,
        of open: [OpenFakeRead]
    ) -> [RecordedCall] {
        var appOwned = Set<OpenFakeRead>()
        var seen = Set<String>()
        for read in open where CoveredScreens.appWide.contains(read.subscription.name) {
            let name = read.subscription.name
            if seen.insert(name).inserted || !CoveredScreens.alsoReadByScreens.contains(name) {
                appOwned.insert(read)
            }
        }
        return reads.subtracting(appOwned).map(\.subscription)
            .sorted { $0.description < $1.description }
    }

    private func content(of view: UIView) -> [String] {
        window.layoutIfNeeded()
        return Self.reached(below: view).map(HostedElement.init)
            .map { "\($0.label) | \($0.value ?? "") | \($0.traits.rawValue)" }
    }

    /// The screens of the window's navigation stack, from its root screen,
    /// then each full-screen cover over them, and the view of the top one. A
    /// new stack, such as another library's, has a root screen of its own,
    /// so it uncovers nothing. A sheet covers nothing, since the screen under
    /// it stays partly in view, and a full-screen cover hides each screen and
    /// sheet under it.
    private func shownScreens() -> ([CoveredScreens.StackScreen], UIView) {
        guard let root = window.rootViewController else { return ([], window) }
        let navigation = controllers(under: root, presented: false)
            .compactMap { $0 as? UINavigationController }
            .first { $0.topViewController != nil }
        let (stack, top): ([UIViewController], UIViewController) =
            if let navigation, let top = navigation.topViewController {
                (navigation.viewControllers, top)
            }
            else {
                ([root], root)
            }
        let covers = fullScreenCovers(over: root)
        return (
            (stack + covers).map(CoveredScreens.StackScreen.init),
            (covers.last ?? top).view
        )
    }

    /// The controllers presented over `root` that cover the whole screen,
    /// the first one presented first. SwiftUI's `fullScreenCover` presents
    /// over the full screen and leaves the screens under it in the window,
    /// reading, so the check counts it as a cover too and fails on it.
    private func fullScreenCovers(over root: UIViewController) -> [UIViewController] {
        var covers: [UIViewController] = []
        var presented = root.presentedViewController
        while let shown = presented {
            if [.fullScreen, .overFullScreen].contains(shown.modalPresentationStyle) {
                covers.append(shown)
            }
            presented = shown.presentedViewController
        }
        return covers
    }
}
