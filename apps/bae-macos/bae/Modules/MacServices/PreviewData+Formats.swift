#if DEBUG
    import BaeKit

    // The save-format presets a shot's `ConfigStore` starts with, which
    // `Outputs.stub()` also reads.
    extension PreviewData {
        // MARK: - Formats

        /// The formats the Save as boards list: FLAC, MP3 and one the person
        /// named for their phone.
        static let savePresets: [BridgeSavePreset] = [
            BridgeSavePreset(
                id: "flac",
                name: "FLAC",
                codec: .flac(bitDepth: .sameAsSource)
            ),
            BridgeSavePreset(
                id: "mp3",
                name: "MP3",
                codec: .mp3(bitrateKbps: 320)
            ),
            BridgeSavePreset(
                id: "phone",
                name: "Phone",
                codec: .aac(bitrateKbps: 256)
            ),
        ]

    }
#endif
