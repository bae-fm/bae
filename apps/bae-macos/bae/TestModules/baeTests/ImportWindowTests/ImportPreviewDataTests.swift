import BaeKit
import Foundation
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices

@Suite("Import preview data")
struct ImportPreviewDataTests {
    @Test("the member rail runs inside the child indent")
    func importListHierarchyRail() {
        #expect(
            ImportListHierarchyLayout.railInset
                < ImportListHierarchyLayout.memberContentInset
        )
    }

    @MainActor
    @Test("smoke preview lists every row below its group under its header")
    func smokePreviewExercisesGroupHierarchy() throws {
        let items = PreviewData.importTabItems(.pending)
        let groupIndex = try #require(
            items.firstIndex { item in
                if case .groupHeader = item { return true }
                return false
            }
        )
        guard case .groupHeader(let groupHeader) = items[groupIndex] else {
            Issue.record("the group's row is its header")
            return
        }

        let headers = items[(groupIndex + 1)...]
            .compactMap { item in
                if case .candidate(_, _, let group) = item {
                    return group?.header
                }
                return nil
            }

        #expect(!headers.isEmpty)
        #expect(headers.allSatisfy { $0 == groupHeader })
    }

    @MainActor
    @Test("smoke preview includes a pending group member")
    func smokePreviewExercisesPendingGroupMember() {
        let hasPendingGroupMember = PreviewData.importTabItems(.pending)
            .contains { item in
                guard case .candidate(_, let row, .some) = item else {
                    return false
                }
                return row.placement == .pending
            }

        #expect(hasPendingGroupMember)
    }

    @MainActor
    @Test("smoke preview combines every queue state")
    func smokePreviewCombinesProductionShapes() {
        let smoke = PreviewData.importSmokeTestScene()
        // The identify count is over the whole queue, one row short of done.
        let counts = PreviewData.importTabCounts
        let queue = counts.pending + counts.done + counts.skipped
        #expect(smoke.store.identificationProgress?.total == queue)
        #expect(smoke.store.identificationProgress?.identified == queue - 1)
    }

    @MainActor
    @Test("smoke mapping represents every candidate file exactly")
    func smokeMappingMatchesCandidateFiles() throws {
        let candidate = PreviewData.importTabCandidate
        let mapping = candidate.draft.mapping
        let candidateFileIDs = Set(
            PreviewData.bridgeCandidateFiles.files.map(\.file.name)
        )
        var representedFileIDs = Set((mapping.images ?? []).map(\.fileId))

        for run in (mapping.trackSides ?? []).flatMap(\.runs) {
            switch run {
            case .track(let row):
                if case .file(let name) = row.source {
                    representedFileIDs.insert(name)
                }
            case .sheet(let sheet, _):
                representedFileIDs.insert(sheet.sheetId)
                if case .describes(let container) = sheet.bound {
                    representedFileIDs.insert(container.fileId)
                }
            }
        }
        for row in mapping.files ?? [] {
            switch row {
            case .file(let file):
                representedFileIDs.insert(file.fileId)
            case .sheet(let sheet):
                representedFileIDs.insert(sheet.sheetId)
            }
        }

        #expect(representedFileIDs == candidateFileIDs)
    }

    @MainActor
    @Test("ignoring the cue preview shows the whole file")
    func ignoredCuePreviewShowsWholeFile() throws {
        let candidate = PreviewData.moreTracksMappingCandidate
        let mapping = candidate.draft.mapping
        let mappings = mapping.trackRows
        let fileSources = mappings.compactMap { mapping -> String? in
            guard case .file(let name) = mapping.source else { return nil }
            return name
        }
        let commitTracks = mappings.map(\.track)

        let folderFiles = PreviewData.moreTracksCandidateFiles.files
        #expect(folderFiles.count == 1)
        #expect(folderFiles[0].file.name == fileSources.first)
        #expect(fileSources.count == 1)
        #expect(commitTracks.count == 1)
        #expect(commitTracks[0].title == "Album Image.flac")
    }

    @MainActor
    @Test("every preview queue row opens its production candidate")
    func everyCandidateRowResolves() {
        let scenes = [
            PreviewData.importTabScene(),
            PreviewData.importSmokeTestScene(),
            PreviewData.releaseQueueScene(),
        ]
        for scene in scenes {
            let keys = scene.itemsByTab.values.flatMap { $0 }
                .compactMap { item -> Data? in
                    switch item {
                    case .candidate(_, let row, _): row.candidateKey
                    case .groupHeader, .invalid: nil
                    }
                }

            #expect(!keys.isEmpty)
            #expect(
                keys.allSatisfy { scene.store.selectedCandidates[$0] != nil }
            )
        }
    }

    @MainActor
    @Test("preview queue covers every pending question and terminal shape")
    func queueCoversProductionShapes() {
        let scene = PreviewData.importTabScene()
        let entries = scene.itemsByTab.values.flatMap { $0 }
        let rows = entries.compactMap { item -> BridgeTriageRow? in
            guard case .candidate(_, let row, _) = item else { return nil }
            return row
        }
        let live = scene.store.selectedCandidates.values.compactMap(\.live)
        #expect(rows.contains { $0.placement == .pending })
        #expect(live.contains { $0.import != nil })
        #expect(rows.contains { $0.placement == .failed })
        #expect(rows.contains { $0.importedRelease != nil })
        #expect(rows.contains { $0.placement == .skipped })
        #expect(
            scene.store.selectedCandidates.values.contains { candidate in
                if case .pending(.sourceTracksUnknown) = candidate.placement {
                    return true
                }
                return false
            }
        )
        #expect(
            rows.contains { $0.live.identifying == .running }
        )
        #expect(
            entries.filter {
                if case .invalid = $0 { return true }
                return false
            }
            .count == 3
        )
    }
}
