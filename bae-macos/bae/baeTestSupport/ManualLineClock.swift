import BaeKit
import Foundation
import QuartzCore

/// The playback bars' clocks, which a test moves by hand: the wall clock and
/// the compositor's advance together, and each wake due by then runs, in
/// order.
final class ManualLineClock: LineClock {
    private(set) var now = Date(timeIntervalSince1970: 1_000_000)
    private(set) var mediaTime: CFTimeInterval = 1_000
    private struct Pending {
        let id: Int
        let date: Date
        let action: @MainActor () -> Void
    }

    private var pending: [Pending] = []
    private var nextId = 0

    /// The dates of the wakes that are set.
    var wakes: [Date] { pending.map(\.date) }

    func wake(
        at date: Date,
        _ action: @escaping @MainActor () -> Void
    ) -> LineWake {
        let id = nextId
        nextId += 1
        pending.append(Pending(id: id, date: date, action: action))
        return LineWake { [weak self] in
            MainActor.assumeIsolated {
                self?.pending.removeAll { $0.id == id }
            }
        }
    }

    func advance(by seconds: TimeInterval) {
        let end = now.addingTimeInterval(seconds)
        while let due = pending.filter({ $0.date <= end })
            .min(by: { $0.date < $1.date })
        {
            pending.removeAll { $0.id == due.id }
            move(to: max(now, due.date))
            due.action()
        }
        move(to: end)
    }

    private func move(to date: Date) {
        mediaTime += date.timeIntervalSince(now)
        now = date
    }
}
