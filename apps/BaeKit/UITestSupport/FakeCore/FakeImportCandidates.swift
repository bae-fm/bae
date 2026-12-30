#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The import candidates a pane opens: each candidate's reads by key, as
    /// the test sets them, and what each of the pane's commands writes, which
    /// the reads of the selected candidate deliver as core's live queries do.
    public final class FakeImportCandidates: Sendable {
        /// What the eight reads of one candidate answer.
        public struct Candidate: Equatable, Sendable {
            public var head: BridgeImportCandidateHead
            public var summary: BridgeCandidateDraftSummary?
            public var albumArtists: BridgeArtistField?
            public var tracks: BridgeCandidateTracks?
            public var files: BridgeCandidateUnplayedFiles?
            public var images: BridgeCandidateImages?
            public var filedAlbum: BridgeDraftAlbum?
            public var leftOut: BridgeLeftOutAudio?

            public init(
                head: BridgeImportCandidateHead,
                summary: BridgeCandidateDraftSummary?,
                albumArtists: BridgeArtistField?,
                tracks: BridgeCandidateTracks?,
                files: BridgeCandidateUnplayedFiles?,
                images: BridgeCandidateImages?,
                filedAlbum: BridgeDraftAlbum?,
                leftOut: BridgeLeftOutAudio?
            ) {
                self.head = head
                self.summary = summary
                self.albumArtists = albumArtists
                self.tracks = tracks
                self.files = files
                self.images = images
                self.filedAlbum = filedAlbum
                self.leftOut = leftOut
            }
        }

        /// A command of a candidate's pane that writes the candidate.
        public enum Command: Equatable, Sendable {
            case selectRelease(BridgePressingLink)
            case setEditField(BridgeCandidateEditField, String)
            case changeLabels([BridgeLabelChange])
            case editAlbumPeople(BridgeCreditsEdit)
            case changeTrack(String, BridgeTrackChange)
            case setCover(BridgeCoverSelection)
            case setSheetPlace(String, BridgeSheetPlace)
            case setSheetBinding(String, String, String?)
            case unlinkRelease
            case clearMetadata
            case readFileTags
            case keepOwnDraft
            case linkSharedAlbum
            case retryCover
            case startImport
        }

        /// The candidates by key.
        public let candidates = Recorded<[Data: Candidate]>([:])
        /// What a command writes: the candidate it acts on as it stands, and
        /// the candidate after it. Nil fails each command.
        public let write = Recorded<
            (@Sendable (Command, Candidate) throws -> Candidate)?
        >(nil)
        /// How core answers *Unlink*, *Reset to file metadata*, *Keep my
        /// info*, *Not sure* and the cover's *Retry*: `failed` when the pane
        /// states why.
        public let paneOutcome = Recorded<BridgePaneOutcome>(.done)
        /// The covers a candidate's picker offers for a request, from the
        /// candidate as it stands.
        public let gallery = Recorded<
            (
                @Sendable (BridgeCoverGalleryRequest, Candidate) ->
                    BridgeCoverGallery
            )?
        >(nil)

        /// The audio files a FILE line of a candidate's CUE sheet can play
        /// from, for the menu that lists them, from the candidate as it
        /// stands.
        public let sheetLineOptions = Recorded<
            (
                @Sendable (BridgeSheetLineId, Candidate) throws ->
                    BridgeSheetLineOptions?
            )?
        >(nil)

        private let line: OwedAnswers
        private let reads = CallLog<@Sendable (Data) -> Void>()

        init(line: OwedAnswers) {
            self.line = line
        }

        /// A read of one part of the selected candidate, which `snapshot`
        /// takes from the candidate with the key the app sets, or from none
        /// where the test set no candidate with that key. A command's write to
        /// that candidate owes the read its new answer.
        func read<Snapshot: Equatable & Sendable>(
            name: String,
            setIdCall: String,
            snapshot: @escaping @Sendable (Data, Candidate?) -> Snapshot
        ) -> SelectedRead<Data, Snapshot> {
            let read = SelectedRead<Data, Snapshot>(
                line: line,
                name: name,
                setIdCall: setIdCall,
                awaitsFirstAnswer: true,
                describeId: { $0.base64EncodedString() },
                snapshot: { [candidates] id in
                    snapshot(id, candidates.value[id])
                }
            )
            reads.record { key in read.changed(id: key) }
            return read
        }

        /// The read of a candidate's cover picker, which the test's
        /// `gallery` answers from the candidate the request names. A
        /// command's write to that candidate owes the read its new answer.
        func coverGallery() -> SelectedRead<
            BridgeCoverGalleryRequest, BridgeCoverGallerySnapshot
        > {
            let read = SelectedRead<
                BridgeCoverGalleryRequest, BridgeCoverGallerySnapshot
            >(
                line: line,
                name: "CoverGallerySubscription",
                setIdCall: "coverGallery.setCandidate",
                awaitsFirstAnswer: true,
                describeId: {
                    "\($0.candidateKey.base64EncodedString()), \(String(describing: $0.focus))"
                },
                snapshot: { [line, gallery, candidates] request in
                    guard let answer = gallery.value,
                        let candidate = candidates.value[request.candidateKey]
                    else {
                        throw line.fail(
                            "The test gave no cover picker for \(request.candidateKey.base64EncodedString())."
                        )
                    }
                    return BridgeCoverGallerySnapshot(
                        request: request,
                        gallery: answer(request, candidate)
                    )
                }
            )
            reads.record { key in
                read.changed { $0.candidateKey == key }
            }
            return read
        }

        /// The read of the choices of one FILE line, which the test's
        /// `sheetLineOptions` answers from the candidate the line names. A
        /// command's write to that candidate owes the read its new answer.
        func sheetLineChoices() -> SelectedRead<
            BridgeSheetLineId, BridgeSheetLineChoicesSnapshot
        > {
            let read = SelectedRead<
                BridgeSheetLineId, BridgeSheetLineChoicesSnapshot
            >(
                line: line,
                name: "SheetLineChoicesSubscription",
                setIdCall: "sheetLineChoices.setId",
                awaitsFirstAnswer: true,
                describeId: { "\($0.sheetId), \($0.fileReference)" },
                snapshot: { [line, sheetLineOptions, candidates] id in
                    guard let answer = sheetLineOptions.value,
                        let candidate = candidates.value[id.candidateKey]
                    else {
                        throw line.fail(
                            "The test gave no choices for \(id.fileReference)."
                        )
                    }
                    return BridgeSheetLineChoicesSnapshot(
                        id: id,
                        value: try answer(id, candidate)
                    )
                }
            )
            reads.record { key in
                read.changed { $0.candidateKey == key }
            }
            return read
        }

        /// Runs `command` on the candidate with `key`, through the test's
        /// `write`, and owes each read of it the candidate after it.
        func run(
            _ command: Command,
            on key: Data,
            calling name: String,
            _ arguments: String
        ) async throws {
            try await line.cancellableWrite(
                name,
                "\(key.base64EncodedString())\(arguments)"
            ) {
                guard let write = write.value,
                    let before = candidates.value[key]
                else {
                    throw line.fail(
                        "The test gave no answer to \(name) for \(key.base64EncodedString())."
                    )
                }
                deliver(try write(command, before), for: key)
            }
        }

        /// Supplies a changed candidate to the reads of its pane.
        public func deliver(_ candidate: Candidate, for key: Data) {
            candidates.change { $0[key] = candidate }
            for changed in reads.all { changed(key) }
        }
    }
#endif
