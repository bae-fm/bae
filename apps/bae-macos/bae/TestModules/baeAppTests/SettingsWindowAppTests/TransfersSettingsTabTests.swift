import AppKit
import BaeKit
import BaeKitServices
import Foundation
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The two pause switches and the two transfer-concurrency controls, and that
/// each writes the direction it names. They are separate settings: how much
/// this machine pushes at once says nothing about how much it pulls.
@MainActor
@Suite("The transfer settings")
struct TransfersSettingsTabTests {
    private static let size = NSSize(width: 520, height: 300)

    @Test("each picker writes its own direction")
    func eachPickerWritesItsOwnDirection() async throws {
        let recorder = TransferConcurrencyRecorder()
        try await HostedInApp.hosting(
            tab(recorder: recorder),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)

            // Uploads first, downloads second, in the order the tab lists them.
            // Item n stands for n + 1 simultaneous transfers.
            let controls = HostedMenus.controls(in: host)
            try #require(controls.count == 2)
            try #require(
                try HostedMenus.choose(5.formatted(), from: controls[0])
            )
            try await Wait.until { !recorder.uploadWrites.isEmpty }
            try #require(
                try HostedMenus.choose(1.formatted(), from: controls[1])
            )
            try await Wait.until { !recorder.downloadWrites.isEmpty }

            #expect(recorder.uploadWrites == [5])
            #expect(recorder.downloadWrites == [1])
        }
    }

    @Test("each pause switch pauses its own direction")
    func eachPauseSwitchPausesItsOwnDirection() async throws {
        let recorder = TransferConcurrencyRecorder()
        try await HostedInApp.hosting(
            tab(recorder: recorder),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)

            // Uploads first, downloads second, in the order the tab lists them.
            let switches = try HostedSwitches.all(in: window)
            try #require(switches.count == 2)
            try HostedSwitches.press(switches[0], in: window)
            try await Wait.until { !recorder.uploadPauses.isEmpty }
            try HostedSwitches.press(switches[1], in: window)
            try await Wait.until { !recorder.downloadPauses.isEmpty }

            #expect(recorder.uploadPauses == [true])
            #expect(recorder.downloadPauses == [true])
        }
    }

    @Test("what is paused names its arrow and its spoken label")
    func whatIsPausedNamesItsArrow() {
        #expect(PausedTransfers(uploads: false, downloads: false) == nil)
        #expect(
            PausedTransfers(uploads: true, downloads: false)?.arrow
                == "\u{2191}"
        )
        #expect(
            PausedTransfers(uploads: false, downloads: true)?.arrow
                == "\u{2193}"
        )
        #expect(
            PausedTransfers(uploads: true, downloads: true)?.arrow == "\u{21C5}"
        )
    }

    /// The tab over the app's stores. Its writes go to `recorder`: the
    /// fixture library is never written to.
    private func tab(recorder: TransferConcurrencyRecorder) -> some View {
        TransfersSettingsTab()
            .environment(recorder.downloads)
            .environment(recorder.sync)
    }

}

@MainActor
@Observable
private final class TransferConcurrencyRecorder {
    var uploadWrites: [UInt32] = []
    var downloadWrites: [UInt32] = []
    var uploadPauses: [Bool] = []
    var downloadPauses: [Bool] = []

    /// Both setters are plain `@Sendable` async closures; each hops to the
    /// main actor, where this recorder's state lives.
    var sync: Sync {
        Sync(
            setSyncPaused: { [self] paused in
                await MainActor.run { uploadPauses.append(paused) }
            },
            setMaxConcurrentUploads: { [self] n in
                await MainActor.run { uploadWrites.append(n) }
            }
        )
    }

    var downloads: Downloads {
        Downloads(
            setDownloadsPaused: { [self] paused in
                await MainActor.run { downloadPauses.append(paused) }
            },
            setMaxConcurrentDownloads: { [self] n in
                await MainActor.run { downloadWrites.append(n) }
            }
        )
    }
}
