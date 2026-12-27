#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore

    /// The fake's save-format and name-pattern reads and writes.
    public class FakeStoredSettings: BridgeSettings, @unchecked Sendable {
        let line: OwedAnswers
        private let saving: Recorded<Saving>
        /// The format that core would make for the next add.
        public let newFormat = Recorded<BridgeSavePreset?>(nil)
        /// The error a format's rename or change of quality answers with, when
        /// the test sets one.
        public let presetWriteError = Recorded<BridgeError?>(nil)
        /// The error that a format's read answers with in place of a changed
        /// format, when the test sets one.
        public let presetReadError = Recorded<BridgeError?>(nil)

        private struct Saving {
            var state: BridgeSaving?
            var read: SilentSaving?
            var presetReads: [String: [FakeSavePreset]] = [:]
            var heldPreset: String?
            var codecPreviews: [BridgeSaveCodec: BridgeSaveFilenamePattern] =
                [:]
            var filenameWrites:
                [[BridgeSaveFilenamePiece]: BridgeSaveFilenamePattern] = [:]
            var folderWrites:
                [[BridgeSaveFolderPiece]: BridgeSaveFolderPattern] = [:]
            var formatChanges: [FormatChange: BridgeSavePreset] = [:]
        }

        /// A preset's switch to another format, which the test answers.
        private struct FormatChange: Hashable {
            let id: String
            let format: BridgeSaveFormat
        }

        init(line: OwedAnswers, saving: BridgeSaving?) {
            self.line = line
            self.saving = Recorded(Saving(state: saving))
            super.init(noHandle: BridgeSettings.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        public override func getSaving() async throws -> BridgeSaving {
            try await line.read("getSaving") {
                saving.value.state ?? LibrarySessionSeed.fake.saving
            }
        }

        public override func subscribeSaving() -> SavingSubscription {
            let read = SilentSaving(line: line)
            saving.change { state in
                state.read = read
                if let value = state.state { read.values.owe(value) }
            }
            return read
        }

        public override func subscribeSavePreset(id: String)
            -> SavePresetSubscription
        {
            line.record("subscribeSavePreset", id)
            let read = FakeSavePreset(line: line, arguments: .of("\(id)"))
            saving.change { state in
                state.presetReads[id, default: []].append(read)
                if state.heldPreset != id {
                    read.values.owe(
                        state.state?.savePresets.first { $0.id == id }
                    )
                }
            }
            return read
        }

        public override func subscribeSaveChoice(selected: String)
            -> SaveChoiceSubscription
        {
            line.record("subscribeSaveChoice", selected)
            return FakeSaveChoice(
                line: line,
                saving: saving.value.state ?? LibrarySessionSeed.fake.saving,
                selected: selected
            )
        }

        public override func addNewSavePreset(zeroDigit: String)
            async throws -> String
        {
            try await line.cancellableWrite("addNewSavePreset", "\(zeroDigit)")
            {
                guard let preset = newFormat.value else {
                    preconditionFailure("the test gave no new save preset")
                }
                return try updateSaving { value in
                    value.savePresets.append(preset)
                    return preset.id
                }
            }
        }

        public override func renameSavePreset(id: String, name: String)
            async throws -> BridgeSavePresetWrite
        {
            try await line.cancellableWrite(
                "renameSavePreset",
                "\(id), \(name)"
            ) {
                if let error = presetWriteError.value { throw error }
                return try updateSaving { value in
                    guard
                        !value.savePresets.contains(where: {
                            $0.id != id && $0.name == name
                        })
                    else { return .nameTaken }
                    var preset =
                        value.savePresets[try presetIndex(id, in: value)]
                    preset.name = name
                    try put(preset, in: &value)
                    return .saved
                }
            }
        }

        public override func changeSavePresetQuality(
            id: String,
            quality: BridgeSaveQuality
        ) async throws {
            try await line.write(
                "changeSavePresetQuality",
                "\(id), \(quality)"
            ) {
                if let error = presetWriteError.value { throw error }
                try updateSaving { value in
                    var preset =
                        value.savePresets[try presetIndex(id, in: value)]
                    preset.codec = try codec(preset.codec, at: quality)
                    try put(preset, in: &value)
                }
            }
        }

        public override func changeSavePresetFormat(
            id: String,
            format: BridgeSaveFormat,
            zeroDigit: String
        ) async throws {
            try await line.write(
                "changeSavePresetFormat",
                "\(id), \(format), \(zeroDigit)"
            ) {
                let change = FormatChange(id: id, format: format)
                guard let changed = saving.value.formatChanges[change] else {
                    throw line.fail(
                        "The test gave no answer for changeSavePresetFormat: \(id), \(format)"
                    )
                }
                try updateSaving { try put(changed, in: &$0) }
            }
        }

        private func presetIndex(_ id: String, in saving: BridgeSaving)
            throws -> Int
        {
            guard
                let index = saving.savePresets.firstIndex(where: {
                    $0.id == id
                })
            else {
                throw BridgeError.Diagnostic(
                    category: .config,
                    detail: "invalid configuration: no export preset \(id)"
                )
            }
            return index
        }

        private func put(
            _ preset: BridgeSavePreset,
            in saving: inout BridgeSaving
        ) throws {
            let index = try presetIndex(preset.id, in: saving)
            saving.savePresets[index] = preset
            if saving.lastSavePreset.id == preset.id {
                saving.lastSavePreset = preset
            }
        }

        /// `codec` at `quality`, which must be a quality of its kind.
        private func codec(
            _ codec: BridgeSaveCodec,
            at quality: BridgeSaveQuality
        ) throws -> BridgeSaveCodec {
            switch (codec, quality) {
            case (.flac, .bitDepth(let depth)): .flac(bitDepth: depth)
            case (.wav, .bitDepth(let depth)): .wav(bitDepth: depth)
            case (.aiff, .bitDepth(let depth)): .aiff(bitDepth: depth)
            case (.mp3, .bitrateKbps(let kbps)): .mp3(bitrateKbps: kbps)
            case (.aac, .bitrateKbps(let kbps)): .aac(bitrateKbps: kbps)
            case (.opusOgg, .bitrateKbps(let kbps)):
                .opusOgg(bitrateKbps: kbps)
            default: throw line.fail("\(codec) has no \(quality)")
            }
        }

        public override func setFilenamePieces(
            pieces: [BridgeSaveFilenamePiece]
        ) async throws {
            try await line.cancellableWrite("setFilenamePieces", "\(pieces)") {
                guard let answer = saving.value.filenameWrites[pieces] else {
                    throw line.fail(
                        "The test gave no answer for setFilenamePieces: \(pieces)"
                    )
                }
                try updateSaving { $0.filenamePattern = answer }
            }
        }

        public override func setFolderPieces(pieces: [BridgeSaveFolderPiece])
            async throws
        {
            try await line.cancellableWrite("setFolderPieces", "\(pieces)") {
                guard let answer = saving.value.folderWrites[pieces] else {
                    throw line.fail(
                        "The test gave no answer for setFolderPieces: \(pieces)"
                    )
                }
                try updateSaving { $0.folderPattern = answer }
            }
        }

        public override func deleteSavePreset(id: String) async throws {
            try await line.cancellableWrite("deleteSavePreset", id) {
                try updateSaving { value in
                    let index = try presetIndex(id, in: value)
                    guard value.canDeleteSavePreset else {
                        throw BridgeError.Diagnostic(
                            category: .config,
                            detail:
                                "invalid configuration: at least one export preset must remain"
                        )
                    }
                    value.savePresets.remove(at: index)
                    if value.lastSavePreset.id == id {
                        value.lastSavePreset = value.savePresets[0]
                    }
                }
            }
        }
    }

    extension FakeStoredSettings {
        /// Gives the save settings that later reads answer with.
        public func startWith(_ settings: BridgeSaving) {
            saving.change { $0.state = settings }
        }

        /// The stored preset with the id `id`.
        public func storedPreset(_ id: String) -> BridgeSavePreset? {
            saving.value.state?.savePresets.first { $0.id == id }
        }

        /// Store `preset` with no call of the app's, as core can for a
        /// replacement that the app has cancelled.
        public func storePreset(_ preset: BridgeSavePreset) throws {
            try updateSaving { try put(preset, in: &$0) }
        }

        /// Store `preset` when the preset `id` switches to `format`, as core
        /// answers that switch.
        public func answerFormatChange(
            of id: String,
            to format: BridgeSaveFormat,
            with preset: BridgeSavePreset
        ) {
            saving.change {
                $0.formatChanges[FormatChange(id: id, format: format)] = preset
            }
        }

        /// Publish this read value when the field writes its pieces.
        public func answerFilenameWrite(with pattern: BridgeSaveFilenamePattern)
        {
            saving.change { $0.filenameWrites[pattern.pieces] = pattern }
        }

        /// Publish this pattern when the last used format changes to `codec`.
        public func answerFilenamePreview(
            of codec: BridgeSaveCodec,
            with pattern: BridgeSaveFilenamePattern
        ) {
            saving.change { $0.codecPreviews[codec] = pattern }
        }

        /// Publish this read value when the field writes its pieces.
        public func answerFolderWrite(with pattern: BridgeSaveFolderPattern) {
            saving.change { $0.folderWrites[pattern.pieces] = pattern }
        }

        /// Leave this preset’s first answer in the fake while its sheet opens.
        public func holdFirstPreset(id: String) {
            saving.change { $0.heldPreset = id }
        }

        /// Let the sheet take its preset through the usual turn of the fake.
        public func oweHeldPreset() {
            saving.change { state in
                guard let id = state.heldPreset else { return }
                state.heldPreset = nil
                let preset = state.state?.savePresets.first { $0.id == id }
                for read in state.presetReads[id] ?? [] {
                    read.values.owe(preset)
                }
            }
        }

        private func updateSaving<Result>(
            _ change: (inout BridgeSaving) throws -> Result
        ) throws -> Result {
            try saving.change { state in
                guard let previous = state.state else {
                    preconditionFailure("the test gave no saving settings")
                }
                var value = previous
                let result = try change(&value)
                value.canDeleteSavePreset = value.savePresets.count > 1
                let codec = value.lastSavePreset.codec
                if codec != previous.lastSavePreset.codec,
                    case .preview = value.filenamePattern.note
                {
                    guard let pattern = state.codecPreviews[codec] else {
                        throw line.fail(
                            "The test gave no file name preview for \(codec)"
                        )
                    }
                    value.filenamePattern = pattern
                }
                guard value != previous else { return result }
                state.state = value
                state.read?.values.owe(value)
                for (id, reads) in state.presetReads
                where state.heldPreset != id {
                    let old = previous.savePresets.first { $0.id == id }
                    let new = value.savePresets.first { $0.id == id }
                    if old != new {
                        for read in reads {
                            if let error = presetReadError.value {
                                read.values.owe(failure: error)
                            }
                            else {
                                read.values.owe(new)
                            }
                        }
                    }
                }
                return result
            }
        }
    }
#endif
