import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import LibraryKit
@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags the window's side edge while a person's page, or one of
/// its See all lists, is open. The page's tile rows depend on how many tiles
/// fit the column, not on the column's width, so a step of the drag reruns the
/// page's body only when it changes that count.
@MainActor
@Suite("A live resize of a person's page")
struct PersonPageResizeTests {
    private static let size = NSSize(width: 1_000, height: 700)
    /// Thirty steps of a point cross at most one count of tiles, since a
    /// tile and its gap are wider than the drag. A crossing reruns the body
    /// a few times as the page reads its rows again; a rerun for each step
    /// would be thirty.
    private static let steps = 30
    private static let rerunsAtACrossing = 10

    private static func reads() -> PersonReads {
        PersonReads.fixed(
            head: BridgePersonHead(
                personId: "person-0",
                name: "Person Name",
                picture: nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: []
            ),
            sections: [
                BridgePersonSection(
                    kind: .works,
                    count: 5,
                    shown: 5,
                    showsSeeAll: true
                )
            ],
            works: (0..<5)
                .map { index in
                    BridgePersonWork(
                        id: Int64(index),
                        work: BridgeWorkSummary(
                            workId: "work-\(index)",
                            title: "Work Title \(index + 1)",
                            composerNames: "Person Name",
                            representativeCover: nil
                        ),
                        part: false,
                        pageWorkId: "work-\(index)"
                    )
                }
        )
    }

    @Test("a step of the drag reruns the page's body only at a column change")
    func pageBody() async throws {
        let recorder = MotionRecorder()
        try await HostedInApp.hosting(
            MacPersonPage(personId: "person-0")
                .environment(Library(personReads: Self.reads()))
                .motionRecorder(recorder)
                .frame(maxWidth: .infinity, maxHeight: .infinity),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let before = try recorder.viewWork.bodies(of: "MacPersonPage")
            try await HostedResize.narrow(window, steps: Self.steps, stride: 1)
            try await SnapshotTestSupport.settle(host)
            let reruns =
                try recorder.viewWork.bodies(of: "MacPersonPage") - before
            #expect(
                reruns < Self.rerunsAtACrossing,
                "the page's body ran \(reruns) times for \(Self.steps) steps"
            )
        }
    }

    @Test("a step of the drag reruns See all's body only at a column change")
    func seeAllBody() async throws {
        let recorder = MotionRecorder()
        try await HostedInApp.hosting(
            MacPersonSeeAll(
                seeAll: PersonSeeAll(
                    personId: "person-0",
                    personName: "Person Name",
                    section: .works
                ),
                list: nil,
                columns: nil
            )
            .environment(Library(personReads: Self.reads()))
            .motionRecorder(recorder)
            .frame(maxWidth: .infinity, maxHeight: .infinity),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let before = try recorder.viewWork.bodies(of: "MacPersonSeeAll")
            try await HostedResize.narrow(window, steps: Self.steps, stride: 1)
            try await SnapshotTestSupport.settle(host)
            let reruns =
                try recorder.viewWork.bodies(of: "MacPersonSeeAll") - before
            #expect(
                reruns < Self.rerunsAtACrossing,
                "See all's body ran \(reruns) times for \(Self.steps) steps"
            )
        }
    }
}
