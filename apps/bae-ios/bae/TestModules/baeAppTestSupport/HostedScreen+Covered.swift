import FakeCore
import UIKit
import XCTest

@testable import ShotsHarness

/// What the hosted screen showed and read, and what each screen under it did
/// when a push hid it (spec 11.8). A screen that is
/// hidden stops its reads, and a screen that Back uncovers reads them again
/// and shows its last content meanwhile.
struct CoveredScreens {
    /// The screens of the navigation stack shown last, the first one at the bottom.
    var stack: [ObjectIdentifier] = []
    /// The subscriptions open then.
    var reads: Set<OpenFakeRead> = []
    /// Those reads in the order the app first made each.
    var order: [OpenFakeRead] = []
    /// What the top screen showed then, or nil when nothing read it.
    var content: [String]?
    /// Each covered screen, by its place in `stack`.
    var covered: [Screen] = []
    /// Whether the test counts the views' work now, during which the harness
    /// reads no screen: a read of the accessibility tree is work of its own.
    var counting = false
    /// Whether the content of the screen just uncovered was compared.
    var comparedContent = false
    /// What the screen just uncovered showed before its reads answered and
    /// when it was covered, when the two differ.
    var changed: (uncovered: [String], covered: [String])?

    struct Screen {
        let reads: [RecordedCall]
        let content: [String]?
    }

    /// The reads that the app's stores keep open for as long as the library
    /// is open, whatever screen shows.
    static let appWide: Set<String> = [
        "CastPickerListsNothingSubscription",
        "CastReceiversSubscription",
        "ConfigSubscription",
        "DownloadCountsSubscription",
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
        let (stack, top) = pushedScreens()
        // A screen that just changed is checked by the next settled wait.
        guard covered.stack.isEmpty || covered.stack == stack else { return }
        covered.stack = stack
        covered.order = fake.openReads
        covered.reads = Set(covered.order)
        covered.content = content(of: top)
    }

    /// Notes what a screen that Back uncovered shows before the fake hands on
    /// the answers that its reads wait for.
    func noteUncoveredContent() {
        guard !covered.comparedContent, !isTransitioning else { return }
        let (stack, top) = pushedScreens()
        guard isPop(to: stack), let before = covered.covered[safe: stack.count - 1]?.content
        else { return }
        covered.comparedContent = true
        let now = content(of: top)
        if now != before { covered.changed = (uncovered: now, covered: before) }
    }

    /// Fails when a screen that a push hid still reads,
    /// or when a screen that Back uncovered does not read again. Runs once the
    /// app has settled.
    func checkCoveredReads(file: StaticString, line: UInt) {
        guard let fake else { return }
        let (stack, top) = pushedScreens()
        let reads = Set(fake.openReads)
        if covered.stack.isEmpty || stack == covered.stack {
            covered.stack = stack
            covered.order = fake.openReads
            covered.reads = reads
            return
        }
        if stack.starts(with: covered.stack) {
            checkPush(reads, of: fake.openReads, file: file, line: line)
        }
        else if isPop(to: stack), covered.covered.indices.contains(stack.count - 1) {
            checkPop(to: stack.count - 1, showing: top, file: file, line: line)
        }
        else {
            covered.covered = []
        }
        covered.stack = stack
        covered.order = fake.openReads
        covered.reads = reads
        covered.content = nil
        covered.comparedContent = false
        covered.changed = nil
    }

    /// Checks that the screen a push hid stopped its reads, and keeps what it
    /// read and showed.
    private func checkPush(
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
        let screen = CoveredScreens.Screen(
            reads: screenReads(covered.reads, of: covered.order),
            content: covered.content
        )
        covered.covered = Array(covered.covered.prefix(covered.stack.count - 1))
        // A push of several screens at once shows none of those between.
        while covered.covered.count < covered.stack.count - 1 {
            covered.covered.append(.init(reads: [], content: nil))
        }
        covered.covered.append(screen)
    }

    /// Checks that the screen that Back uncovered at `depth` reads what it read and shows what it showed.
    private func checkPop(to depth: Int, showing top: UIView, file: StaticString, line: UInt) {
        guard let fake else { return }
        let screen = covered.covered[depth]
        let reads = screenReads(Set(fake.openReads), of: fake.openReads)
        var open = reads
        let missing = screen.reads.filter { read in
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
        covered.covered.removeSubrange((depth)...)
        // A change that the covered screen made, such as a setting,
        // shows at once on the uncovered one. Anything else it showed
        // that it does not keep showing, such as a loading state, fails.
        if let changed = covered.changed {
            XCTAssertEqual(
                changed.uncovered,
                content(of: top),
                "The uncovered screen shows neither its last content \(changed.covered) "
                    + "nor what its reads answer.",
                file: file,
                line: line
            )
        }
    }

    private func isPop(to stack: [ObjectIdentifier]) -> Bool {
        stack.count < covered.stack.count && covered.stack.starts(with: stack)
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
        return ShotVoiceOver.reached(below: view).map(HostedElement.init)
            .map { "\($0.label) | \($0.value ?? "") | \($0.traits.rawValue)" }
    }

    /// The screens of the window's navigation stack, from its root screen,
    /// and the view of the top one. A new stack, such as another library's,
    /// has a root screen of its own, so it uncovers nothing. A sheet covers
    /// nothing, since the screen under it stays partly in view.
    private func pushedScreens() -> ([ObjectIdentifier], UIView) {
        guard let root = window.rootViewController else { return ([], window) }
        var pending = [root]
        while let controller = pending.popLast() {
            guard let navigation = controller as? UINavigationController else {
                pending.append(contentsOf: controller.children)
                continue
            }
            if let shown = navigation.topViewController {
                return (navigation.viewControllers.map(ObjectIdentifier.init), shown.view)
            }
        }
        return ([ObjectIdentifier(root)], root.view)
    }
}

extension Array {
    fileprivate subscript(safe index: Int) -> Element? {
        indices.contains(index) ? self[index] : nil
    }
}
