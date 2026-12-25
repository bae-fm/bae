import SwiftUI

/// The clock of a view that words days against now: the current moment, and
/// the center that posts `NSCalendarDayChanged` as the calendar day changes,
/// and after the device wakes on a later day.
public final class DayClock: Sendable {
    public let now: @MainActor @Sendable () -> Date
    public let center: NotificationCenter

    public init(
        now: @escaping @MainActor @Sendable () -> Date,
        center: NotificationCenter
    ) {
        self.now = now
        self.center = center
    }

    public static let system = DayClock(now: { .now }, center: .default)
}

extension EnvironmentValues {
    /// The clock `CalendarDayReader` reads.
    @Entry
    public var dayClock: DayClock = .system
}

/// Gives `content` the moment to word days against, and draws it again as the
/// calendar day changes. A shot's `clockNow` fixes the moment.
public struct CalendarDayReader<Content: View>: View {
    @CountsBody(CalendarDayReader.self)
    private var countsBody

    @Environment(\.dayClock)
    private var clock
    @Environment(\.clockNow)
    private var clockNow

    /// How many changes of day the view heard of. `body` reads the count, so
    /// that SwiftUI draws the content again at each change.
    @State
    private var dayChanges = 0

    private let content: (Date) -> Content

    public init(@ViewBuilder content: @escaping (Date) -> Content) {
        self.content = content
    }

    public var body: some View {
        _ = dayChanges
        return content(clockNow ?? clock.now())
            // The system posts the change off the main thread.
            .onReceive(
                clock.center.publisher(for: .NSCalendarDayChanged)
                    .receive(on: DispatchQueue.main)
            ) { _ in
                dayChanges += 1
            }
            .countsLayout(countsBody)
    }
}
