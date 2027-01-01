import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeSettingsTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The transfer settings")
struct MacSettingsTransfersTests {
    /// The counts of a download queue that holds nothing, held back by `wait`.
    private static func emptyQueue(
        wait: BridgeQueueWait? = nil
    ) -> BridgeDownloadCounts {
        BridgeDownloadCounts(
            total: BridgeDownloadProgress(
                queued: 0,
                active: 0,
                waiting: 0,
                failed: 0
            ),
            hasEntries: false,
            hasFailures: false,
            wait: wait,
            paused: wait == .paused
        )
    }

    /// Core's first answer to the read of the download counts: the queue runs.
    private static func downloadsRun(_ app: FakeApp) {
        app.handle.fakeTransfers.oweDownloadCounts(emptyQueue())
    }

    @Test("Pause downloads has no switch before core says whether they are")
    func downloadPauseShowsOnlyOnceRead() async throws {
        try await SettingsInteractionWindow.open(.transfers) { settings in
            #expect(
                try !settings.nodes()
                    .contains {
                        $0.controlName == "Pause downloads"
                    }
            )
            settings.app.handle.fakeTransfers.oweDownloadCounts(
                Self.emptyQueue(wait: .paused)
            )
            try await settings.settled()
            try settings.expectSwitch("Pause downloads", on: true)
            try settings.expectLabel(containing: "Downloads paused")
        }
    }

    @Test("Pausing uploads marks uploads as paused in the sidebar")
    func pausingUploadsShowsTheUploadsBadge() async throws {
        try await SettingsInteractionWindow.open(
            .transfers,
            prepare: Self.downloadsRun
        ) { settings in
            try await settings.changeSwitch(
                "Pause uploads",
                to: true,
                .settings(.toggleSettingsUploads),
                calls: [RecordedCall("setSyncPaused", "true")]
            ) { () throws in
                try settings.expectLabel(containing: "Uploads paused")
                try settings.expectSwitch("Pause downloads", on: false)
            }
        }
    }

    @Test("Pausing downloads marks downloads as paused in the sidebar")
    func pausingDownloadsShowsTheDownloadsBadge() async throws {
        try await SettingsInteractionWindow.open(
            .transfers,
            prepare: Self.downloadsRun
        ) { settings in
            let toggle = try settings.expectSwitch("Pause downloads", on: false)
            try await settings.interact(
                .settings(.toggleSettingsDownloads),
                calls: [RecordedCall("setDownloadsPaused", "true")]
            ) {
                try settings.click(toggle)
                try await settings.settled()
                settings.app.handle.fakeTransfers.oweDownloadCounts(
                    Self.emptyQueue(wait: .paused)
                )
            } check: {
                try settings.expectSwitch("Pause downloads", on: true)
                try settings.expectLabel(containing: "Downloads paused")
                try settings.expectSwitch("Pause uploads", on: false)
            }
        }
    }

    @Test("Turning uploads on again leaves downloads paused")
    func resumingUploadsLeavesTheDownloadsBadge() async throws {
        let seed = LibrarySessionSeed(
            uploadsPaused: true,
            saving: LibrarySessionSeed.fake.saving,
            recordedStorage: LibrarySessionSeed.fake.recordedStorage
        )
        try await SettingsInteractionWindow.open(
            .transfers,
            seed: seed,
            prepare: {
                $0.handle.fakeTransfers.oweDownloadCounts(
                    Self.emptyQueue(wait: .paused)
                )
            },
            body: { settings in
                try settings.expectSwitch("Pause downloads", on: true)
                try await settings.changeSwitch(
                    "Pause uploads",
                    to: false,
                    .settings(.toggleSettingsUploads),
                    calls: [RecordedCall("setSyncPaused", "false")]
                ) { () throws in
                    try settings.expectSwitch("Pause downloads", on: true)
                    try settings.expectLabel(containing: "Downloads paused")
                }
            }
        )
    }

    @Test("Changing uploads at once keeps the download limit")
    func changingUploadsLeavesTheDownloadLimit() async throws {
        try await SettingsInteractionWindow.open(.transfers) { settings in
            try await settings.withKeyFocus {
                try await settings.choose(
                    "5",
                    in: "Uploads at once",
                    .settings(.changeSettingsUploadLimit),
                    calls: [RecordedCall("setMaxConcurrentUploads", "5")]
                ) {
                    try settings.expectChoice("3", in: "Downloads at once")
                }
            }
        }
    }

    @Test("Changing downloads at once keeps the upload limit")
    func changingDownloadsLeavesTheUploadLimit() async throws {
        try await SettingsInteractionWindow.open(.transfers) { settings in
            try await settings.withKeyFocus {
                try await settings.choose(
                    "1",
                    in: "Downloads at once",
                    .settings(.changeSettingsDownloadLimit),
                    calls: [RecordedCall("setMaxConcurrentDownloads", "1")]
                ) {
                    try settings.expectChoice("3", in: "Uploads at once")
                }
            }
        }
    }

    @Test("What is paused names its arrow")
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
}
