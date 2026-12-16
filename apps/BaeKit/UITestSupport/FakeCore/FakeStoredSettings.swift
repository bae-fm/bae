#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The fake's stored preferences and save-format reads.
    public class FakeStoredSettings: BridgeSettings, @unchecked Sendable {
        let line: OwedAnswers
        public let config: FakeConfig
        let configState: Recorded<BridgeConfig?>
        private let owesInitialConfig: Bool
        private let saving: Recorded<Saving>
        public let detailWriteError = Recorded<BridgeError?>(nil)

        private struct Saving {
            var state: BridgeSaving?
            var read: SilentSaving?
            var presetReads: [String: [FakeSavePreset]] = [:]
            var heldPreset: String?
        }

        init(line: OwedAnswers, seed: FakeSettingsSeed?) {
            self.line = line
            config = FakeConfig(line: line)
            configState = Recorded(seed?.config)
            owesInitialConfig = seed != nil
            self.saving = Recorded(Saving(state: seed?.saving))
            super.init(noHandle: BridgeSettings.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        var savingState: BridgeSaving? { saving.value.state }

        public override func subscribeConfig() -> ConfigSubscription {
            line.record("subscribeConfig")
            config.values.made()
            if owesInitialConfig, let value = configState.value {
                config.values.owe(value)
            }
            return config
        }

        public override func setAlbumHeadDetail(detail: BridgeAlbumHeadDetail)
            async throws
        {
            try await line.call("setAlbumHeadDetail", "\(detail)") {
                if let error = detailWriteError.value { throw error }
                updateConfig { $0.albumHeadDetail = detail }
            }
        }

        public override func setPauseBetweenSides(enabled: Bool)
            async throws
        {
            try await line.call("setPauseBetweenSides", "\(enabled)") {
                updateConfig { $0.pauseBetweenSides = enabled }
            }
        }

        public override func setSidePauseCountdown(
            countdown: BridgeSidePauseCountdown
        )
            async throws
        {
            try await line.call("setSidePauseCountdown", "\(countdown)") {
                updateConfig { $0.sidePauseCountdown = countdown }
            }
        }

        public override func setLoudness(loudness: BridgeLoudness)
            async throws
        {
            try await line.call("setLoudness", "\(loudness)") {
                updateConfig { $0.loudness = loudness }
            }
        }

        public override func setMaxConcurrentUploads(n: UInt32)
            async throws
        {
            try await line.call("setMaxConcurrentUploads", "\(n)") {
                updateConfig { $0.maxConcurrentUploads = n }
            }
        }

        public override func setMaxConcurrentDownloads(n: UInt32)
            async throws
        {
            try await line.call("setMaxConcurrentDownloads", "\(n)") {
                updateConfig { $0.maxConcurrentDownloads = n }
            }
        }

        public override func setIdentifyAutomatically(enabled: Bool)
            async throws
        {
            try await line.call("setIdentifyAutomatically", "\(enabled)") {
                updateConfig { $0.identifyAutomatically = enabled }
            }
        }

        public override func setImportWhenIdentified(enabled: Bool)
            async throws
        {
            try await line.call("setImportWhenIdentified", "\(enabled)") {
                updateConfig { $0.importWhenIdentified = enabled }
            }
        }

        public override func setImportDestination(
            destination: BridgeImportDestination
        )
            async throws
        {
            try await line.call("setImportDestination", "\(destination)") {
                updateConfig { $0.importDestination = destination }
            }
        }

        public override func setSaveEmbedCover(on: Bool)
            async throws
        {
            try await line.call("setSaveEmbedCover", "\(on)") {
                updateConfig { $0.saveExtras.embedCover = on }
            }
        }

        public override func setSaveCoverFile(on: Bool)
            async throws
        {
            try await line.call("setSaveCoverFile", "\(on)") {
                updateConfig { $0.saveExtras.coverFile = on }
            }
        }

        public override func setSaveLoudnessTags(on: Bool)
            async throws
        {
            try await line.call("setSaveLoudnessTags", "\(on)") {
                updateConfig { $0.saveExtras.loudnessTags = on }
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
            let read = FakeSavePreset(line: line)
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

        public override func addSavePreset(preset: BridgeSavePreset)
            async throws -> BridgeSavePresetWrite
        {
            try await line.call("addSavePreset", presetArguments(preset)) {
                updateSaving { value in
                    guard
                        !value.savePresets.contains(where: {
                            $0.name == preset.name
                        })
                    else { return .nameTaken }
                    value.savePresets.append(preset)
                    return .saved
                }
            }
        }

        public override func replaceSavePreset(preset: BridgeSavePreset)
            async throws -> BridgeSavePresetWrite
        {
            try await line.call("replaceSavePreset", presetArguments(preset)) {
                try updateSaving { value in
                    guard
                        !value.savePresets.contains(where: {
                            $0.id != preset.id && $0.name == preset.name
                        })
                    else { return .nameTaken }
                    guard
                        let index = value.savePresets.firstIndex(where: {
                            $0.id == preset.id
                        })
                    else {
                        throw BridgeError.Diagnostic(
                            category: .config,
                            detail:
                                "invalid configuration: no export preset \(preset.id)"
                        )
                    }
                    value.savePresets[index] = preset
                    if value.lastSavePreset.id == preset.id {
                        value.lastSavePreset = preset
                    }
                    return .saved
                }
            }
        }

        private func presetArguments(_ preset: BridgeSavePreset) -> String {
            "\(preset.id), \(preset.name), \(preset.codec)"
        }

        public override func setFilenamePieces(
            pieces: [BridgeSaveFilenamePiece]
        ) async throws {
            try await line.call("setFilenamePieces", "\(pieces)") {
                updateSaving {
                    $0.filenamePieces = pieces
                    $0.filenamePatternError = pieces.isEmpty ? .empty : nil
                }
            }
        }

        public override func setFolderPieces(pieces: [BridgeSaveFolderPiece])
            async throws
        {
            try await line.call("setFolderPieces", "\(pieces)") {
                updateSaving {
                    $0.folderPieces = pieces
                    $0.folderPatternError = pieces.isEmpty ? .empty : nil
                }
            }
        }

        public override func deleteSavePreset(id: String) async throws {
            try await line.call("deleteSavePreset", id) {
                try updateSaving { value in
                    guard
                        let index = value.savePresets.firstIndex(where: {
                            $0.id == id
                        })
                    else {
                        throw BridgeError.Diagnostic(
                            category: .config,
                            detail:
                                "invalid configuration: no export preset \(id)"
                        )
                    }
                    guard value.savePresets.count > 1 else {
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
        func updateConfig(_ change: (inout BridgeConfig) throws -> Void)
            rethrows
        {
            try configState.change { current in
                guard var value = current else {
                    preconditionFailure(
                        "the test gave no preferences to update"
                    )
                }
                try change(&value)
                guard value != current else { return }
                current = value
                if owesInitialConfig {
                    config.values.owe(value)
                }
                else {
                    config.values.deliver(value)
                }
            }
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
        ) rethrows -> Result {
            try saving.change { state in
                guard let previous = state.state else {
                    preconditionFailure("the test gave no saving settings")
                }
                var value = previous
                let result = try change(&value)
                guard value != previous else { return result }
                state.state = value
                state.read?.values.owe(value)
                for (id, reads) in state.presetReads
                where state.heldPreset != id {
                    let old = previous.savePresets.first { $0.id == id }
                    let new = value.savePresets.first { $0.id == id }
                    if old != new {
                        for read in reads { read.values.owe(new) }
                    }
                }
                return result
            }
        }
    }
#endif
