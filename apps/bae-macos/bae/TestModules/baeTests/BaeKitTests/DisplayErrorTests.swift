import BaeKit
import FakeCore
import Foundation
import OSLog
import Testing

/// These pin that a failure on its way to a human reads as core's keyed line,
/// never the generated enum's reflection — through `DisplayError` and through
/// Foundation's own `localizedDescription` alike — that the opaque detail
/// survives for the copy button, and that an error core says has no line
/// produces nothing at all rather than a blank one.
@Suite("DisplayError from any Error")
struct DisplayErrorTests {
    @Test("a bridge diagnostic renders its category's line, not the enum dump")
    func diagnosticRendersCategoryLine() throws {
        let error = BridgeError.Diagnostic(
            category: .database,
            detail: "no such table: albums"
        )

        let displayed = try #require(DisplayError(error as any Error))

        #expect(displayed.line == BridgeErrorCategory.database.localizedLine)
        // The whole point: the raw dump never reaches the user.
        #expect(!displayed.line.contains("BridgeError"))
        #expect(!displayed.line.contains("no such table"))
        // …but it is still there for "Copy details".
        #expect(displayed.detail == "no such table: albums")
    }

    /// The welcome offers to discard an unfinished join its listing failed
    /// on, by the library id core names in the failure; any other failure
    /// names none.
    @Test("a failure names the library whose unfinished join cannot be read")
    func unreadableInstallationNamesItsLibrary() {
        let unreadable = BridgeError.Diagnostic(
            category: .unfinishedInstallationUnreadable(libraryId: "lib-1"),
            detail: "invalid store settings"
        )
        #expect(unreadable.unreadableInstallationLibraryId == "lib-1")
        #expect(
            BridgeError.Diagnostic(category: .config, detail: "no join")
                .unreadableInstallationLibraryId == nil
        )
        #expect(BridgeError.Cancelled.unreadableInstallationLibraryId == nil)
    }

    /// The line for a receiver that asks to wait names the receiver and
    /// carries the wait it asked for, written as a length of time in the
    /// current locale, never as the catalog's unfilled placeholder.
    @Test(
        "an AirPlay back-off line names the receiver and the wait it asked for"
    )
    func backOffLineNamesTheWait() {
        let line =
            BridgeErrorCategory.airPlayBackOff(
                receiver: "Kitchen",
                seconds: 30
            )
            .localizedLine

        #expect(line.hasPrefix("Kitchen"))
        #expect(line.contains("30"))
        #expect(!line.contains("%"))
        #expect(!line.contains("{"))
    }

    /// Core says this category's line names the whole fault, so its detail,
    /// the same sentence again in English, is not shown or offered.
    @Test("a category whose line says it all shows the line alone")
    func repeatedDetailIsNotShown() throws {
        let error = BridgeError.Diagnostic(
            category: .filesAlreadyImported,
            detail: "this device already imported these files, as release r1"
        )

        let displayed = try #require(DisplayError(error as any Error))

        #expect(
            displayed.line
                == BridgeErrorCategory.filesAlreadyImported.localizedLine
        )
        #expect(displayed.detail == nil)
        #expect(displayed.detailSummary == nil)
    }

    /// Core says whether retrying can get past a failure: a busy database
    /// can pass when asked again, a damaged one never does, and the answer
    /// survives a caller's rewording. Prose the UI wrote rules nothing out.
    @Test("a failure offers Retry only when core says a retry can help")
    func retryFollowsCore() throws {
        let busy = try #require(
            DisplayError(
                BridgeError.Diagnostic(
                    category: .databaseBusy,
                    detail: "database is locked"
                )
                    as any Error
            )
        )
        let damaged = try #require(
            DisplayError(
                BridgeError.Diagnostic(
                    category: .databaseDamaged,
                    detail: "damaged database"
                )
                    as any Error
            )
        )

        #expect(busy.offersRetry)
        #expect(!damaged.offersRetry)
        #expect(!damaged.addingContext("Save failed").offersRetry)
        #expect(damaged.retryAction {} == nil)
        #expect(DisplayError(line: "Could not load the image").offersRetry)
    }

    @Test("a not-found renders its entity's line and has no detail to disclose")
    func notFoundRendersEntityLine() throws {
        let error = BridgeError.NotFound(entity: .library, id: "library-1")

        let displayed = try #require(DisplayError(error as any Error))

        #expect(displayed.line == BridgeEntityKind.library.notFoundLine)
        #expect(!displayed.line.contains("BridgeError"))
        #expect(displayed.detail == nil)
    }

    /// The user cancelled. That says nothing back to them, so there is nothing to
    /// display — not an empty line, which is what used to open a blank alert.
    @Test("a cancellation produces no error to display")
    func cancelledProducesNothing() {
        #expect(DisplayError(BridgeError.Cancelled as any Error) == nil)
        #expect(BridgeError.Cancelled.localizedLine == nil)
    }

    @Test("Swift's cancellation produces no error to display")
    func swiftCancellationProducesNothing() {
        #expect(DisplayError(CancellationError() as any Error) == nil)
    }

    /// The fallback is what lets a `catch` be routed without first proving what it
    /// can throw: a Swift-origin error keeps its own prose.
    @Test("a Swift-origin error passes through unchanged")
    func swiftErrorPassesThrough() throws {
        struct Failure: LocalizedError {
            var errorDescription: String? { "Couldn't read the file" }
        }

        let displayed = try #require(DisplayError(Failure() as any Error))

        #expect(displayed.line == "Couldn't read the file")
        #expect(displayed.detail == nil)
    }

    /// What a `catch` sees is `any Error`, and what Foundation shows for one is
    /// its `localizedDescription`. For a bridge error that is core's keyed line,
    /// with the counts its category carries, not the generated enum's
    /// reflection.
    @Test("a bridge error's localizedDescription is core's line")
    func localizedDescriptionIsCoreLine() {
        let diagnostic: any Error = BridgeError.Diagnostic(
            category: .network,
            detail: "connection reset"
        )
        let counted: any Error = BridgeError.Diagnostic(
            category: .metadataTrackCount(folderTracks: 9, releaseTracks: 10),
            detail: "track count"
        )
        let notFound: any Error = BridgeError.NotFound(
            entity: .library,
            id: "library-1"
        )

        #expect(
            diagnostic.localizedDescription
                == BridgeErrorCategory.network.localizedLine
        )
        #expect(!diagnostic.localizedDescription.contains("BridgeError"))
        #expect(!diagnostic.localizedDescription.contains("connection reset"))
        #expect(
            diagnostic.localizedDescription == DisplayError(diagnostic)?.line
        )
        #expect(
            counted.localizedDescription
                == BridgeErrorCategory.metadataTrackCount(
                    folderTracks: 9,
                    releaseTracks: 10
                )
                .localizedLine
        )
        #expect(
            notFound.localizedDescription
                == BridgeEntityKind.library.notFoundLine
        )
    }

    @Test("context preserves the typed error line and diagnostic detail")
    func contextPreservesTypedError() throws {
        let displayed = try #require(
            DisplayError(
                BridgeError.Diagnostic(
                    category: .network,
                    detail: "connection reset"
                ) as any Error
            )
        )

        #expect(
            displayed.addingContext("Downloads (/Volumes/Music)").line
                == "Downloads (/Volumes/Music): \(displayed.line)"
        )
        #expect(
            displayed.addingContext("Downloads (/Volumes/Music)").detail
                == "connection reset"
        )
    }

    /// The category line names a *class* of failure ("Something went wrong."),
    /// so on its own it identifies nothing. `detailSummary` is the concrete
    /// fault, short enough for every surface to render beside that line rather
    /// than behind a control the reader has to find.
    @Test("the concrete fault reads as a compact secondary line")
    func detailSummaryIsTheConcreteFault() throws {
        let displayed = try #require(
            DisplayError(
                BridgeError.Diagnostic(
                    category: .internal,
                    detail:
                        "sync cycle: pull Store commits: database: retained Merge replay has an unresolved foreign-key dependency"
                ) as any Error
            )
        )

        let summary = try #require(displayed.detailSummary)
        #expect(summary.hasPrefix("sync cycle: pull Store commits"))
        #expect(summary.hasSuffix("unresolved foreign-key dependency"))
        #expect(
            displayed.line != summary,
            "the headline stays the localized line"
        )
    }

    /// A multi-line chain still has to fit one secondary line, and a very long
    /// one is cut rather than allowed to push the rest of a banner off screen —
    /// the full text stays on `detail` for the copy button.
    @Test(
        "a multi-line or overlong detail summarizes to its bounded first line"
    )
    func detailSummaryIsBoundedToOneLine() throws {
        let multiline = try #require(
            DisplayError(
                BridgeError.Diagnostic(
                    category: .database,
                    detail: "no such table: albums\nbacktrace:\n  frame 0"
                ) as any Error
            )
        )
        #expect(multiline.detailSummary == "no such table: albums")

        let long = String(repeating: "context ", count: 60) + "end"
        let overlong = try #require(
            DisplayError(
                BridgeError.Diagnostic(category: .database, detail: long)
                    as any Error
            )
        )
        let summary = try #require(overlong.detailSummary)
        #expect(summary.hasSuffix("…"))
        #expect(summary.count < long.count)
        #expect(overlong.detail == long, "the full chain survives for copying")
    }

    /// Nothing to say means nothing shown — a blank secondary line under the
    /// headline would read as a fault with no name.
    @Test("an error with no detail has no summary")
    func noDetailNoSummary() throws {
        let notFound = try #require(
            DisplayError(
                BridgeError.NotFound(entity: .library, id: "a") as any Error
            )
        )
        #expect(notFound.detailSummary == nil)

        let blank = try #require(
            DisplayError(
                BridgeError.Diagnostic(category: .internal, detail: "  \n ")
                    as any Error
            )
        )
        #expect(blank.detailSummary == nil)
    }

    @Test(
        "long diagnostics expose a bounded opening excerpt and retain the full detail"
    )
    func longDiagnosticExcerpt() throws {
        let detail =
            String(repeating: "opening context ", count: 40)
            + "terminal context"
        let displayed = try #require(
            DisplayError(
                BridgeError.Diagnostic(category: .database, detail: detail)
                    as any Error
            )
        )
        let excerpt = try #require(displayed.detailExcerpt)

        #expect(excerpt.hasPrefix("opening context"))
        #expect(excerpt.hasSuffix("…"))
        #expect(excerpt.count < detail.count)
        #expect(displayed.detail == detail)
    }
}

/// The line of a person's failed lookup.
extension DisplayErrorTests {
    /// A person's failed lookup names the person in its line, and keeps
    /// the source that failed for the details.
    @Test("a failed person lookup's line names the person")
    func personLookupLineNamesThePerson() throws {
        let displayed = try #require(
            DisplayError(
                BridgeError.Diagnostic(
                    category: .personLookupFailed(person: "Test Person"),
                    detail:
                        "Test Person's data could not be fetched: Wikipedia could not be asked"
                ) as any Error
            )
        )

        #expect(displayed.line.contains("Test Person"))
        #expect(!displayed.line.contains("%@"))
        #expect(displayed.detail?.contains("Wikipedia") == true)
    }

    /// An answer bae cannot read names the catalog that sent it, and keeps
    /// the cause for the details.
    @Test("an unreadable catalog answer's line names the catalog")
    func unreadableCatalogAnswerLineNamesTheCatalog() throws {
        let displayed = try #require(
            DisplayError(
                BridgeError.Diagnostic(
                    category: .catalogAnswerUnreadable(catalog: "MusicBrainz"),
                    detail: "MusicBrainz API error: missing field `title`"
                ) as any Error
            )
        )

        #expect(displayed.line == "MusicBrainz sent an answer bae cannot read.")
        #expect(displayed.detail?.contains("missing field") == true)
    }

    /// A catalog's failed lookup names the catalog and what happened in its
    /// line, and keeps the cause for the details.
    @Test("a failed catalog lookup's line names the catalog")
    func catalogLookupLineNamesTheCatalog() throws {
        let displayed = try #require(
            DisplayError(
                BridgeError.Diagnostic(
                    category: .catalogLookupFailed(
                        catalog: "Cover Art Archive",
                        failure: .network
                    ),
                    detail: "Cover Art Archive request failed: dns error"
                ) as any Error
            )
        )

        #expect(displayed.line == "Could not reach Cover Art Archive.")
        #expect(displayed.detail?.contains("dns error") == true)
    }
}

extension DisplayErrorTests {
    /// A diagnostic playback failure crosses the bridge as whose it is and its
    /// detail, and shows as the diagnostic of its category does.
    @Test("a diagnostic playback failure shows as its diagnostic does")
    func playbackDiagnosticShowsAsItsDiagnosticDoes() throws {
        let failure = BridgePlaybackErrorReason.diagnostic(
            failure: .internal,
            detail: "the decoder stopped"
        )
        let error = BridgeError.Diagnostic(
            category: .internal,
            detail: "the decoder stopped"
        )

        let displayed = try #require(DisplayError(error as any Error))

        #expect(DisplayError(failure) == displayed)
    }
}

/// What a `catch` logs of an error and gets back to show.
extension DisplayErrorTests {
    @Test(
        "a cancellation or a closed library's call logs no error and shows nothing",
        arguments: [BridgeError.Cancelled, BridgeError.ShuttingDown]
    )
    func nothingToShowLogsNoError(_ error: BridgeError) {
        let logged = LogCapture()

        let shown = LogCapture.$current.withValue(logged) {
            Logger.bae("DisplayErrorTests").failure("rename failed", error)
        }

        #expect(shown == nil)
        #expect(
            logged.lines == [
                "debug [DisplayErrorTests] rename failed, with nothing to show: \(String(reflecting: error))"
            ]
        )
    }

    @Test("a failure is logged as an error and shown")
    func failureLogsAnError() {
        let error = BridgeError.Diagnostic(
            category: .database,
            detail: "no such table: albums"
        )
        let logged = LogCapture()

        let shown = LogCapture.$current.withValue(logged) {
            Logger.bae("DisplayErrorTests").failure("rename failed", error)
        }

        #expect(shown == DisplayError(error as any Error))
        #expect(
            logged.lines == [
                "error [DisplayErrorTests] rename failed: \(String(reflecting: error))"
            ]
        )
    }

    @Test("a failure reported as a bug is logged and shown")
    func aFailureIsReportedAsABugAndShown() {
        let error = BridgeError.Diagnostic(
            category: .database,
            detail: "no such table: albums"
        )
        let reporter = RecordingBugReporter()

        let shown = Logger.bae("DisplayErrorTests")
            .reportFailureAsBug(
                error,
                operation: "rename",
                detail: "renaming failed",
                to: BugReports(reporter)
            )

        #expect(shown == DisplayError(error as any Error))
        #expect(reporter.operations == ["rename"])
    }

    @Test(
        "a cancellation or a closed library's call is no bug",
        arguments: [BridgeError.Cancelled, BridgeError.ShuttingDown]
    )
    func nothingToShowReportsNoBug(_ error: BridgeError) {
        let logged = LogCapture()
        let reporter = RecordingBugReporter()

        let shown = LogCapture.$current.withValue(logged) {
            Logger.bae("DisplayErrorTests")
                .reportFailureAsBug(
                    error,
                    operation: "rename",
                    detail: "renaming failed",
                    to: BugReports(reporter)
                )
        }

        #expect(shown == nil)
        #expect(reporter.operations.isEmpty)
        #expect(
            logged.lines == [
                "debug [DisplayErrorTests] rename failed, with nothing to show: \(String(reflecting: error))"
            ]
        )
    }
}
