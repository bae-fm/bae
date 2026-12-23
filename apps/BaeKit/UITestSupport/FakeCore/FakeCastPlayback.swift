#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The receivers and destination of playback in the fake library.
    final class FakeCastPlayback: @unchecked Sendable {
        private let line: OwedAnswers
        private let playbackValues: FakePlaybackValues
        private let receivers = Recorded<[BridgeListedCastReceiver]?>(nil)
        private let receiverReads = CallLog<FakeCastReceivers>()
        private let listsNothingReads = CallLog<FakeCastListsNothing>()
        /// How many times casting stopped, which ends a cast still connecting.
        private let stops = Recorded(0)

        private let onCastEnabled: @Sendable (Bool) -> Void
        private let onCastTranscodeFormat:
            @Sendable (BridgeCastTranscodeFormat)
                -> Void

        init(
            line: OwedAnswers,
            playbackValues: FakePlaybackValues,
            onCastEnabled: @escaping @Sendable (Bool) -> Void,
            onCastTranscodeFormat:
                @escaping @Sendable (BridgeCastTranscodeFormat)
                -> Void
        ) {
            self.line = line
            self.playbackValues = playbackValues
            self.onCastEnabled = onCastEnabled
            self.onCastTranscodeFormat = onCastTranscodeFormat
        }

        func seedReceivers(_ listed: [BridgeListedCastReceiver]?) {
            receivers.change { $0 = listed }
        }

        /// Core finds `listed` while the app listens.
        func findReceivers(_ listed: [BridgeListedCastReceiver]) {
            seedReceivers(listed)
            for read in receiverReads.all { read.owe(listed) }
            for read in listsNothingReads.all { read.owe(listed.isEmpty) }
        }

        func owePlaybackIfCasting() {
            if let active = receivers.value?.first(where: \.isCasting) {
                oweCastPlayback(.on(device: active.receiver))
            }
        }

        func startCastDiscovery(asker: BridgeBrowsingFor) {
            line.record(.startCastDiscovery, "\(asker)")
        }

        func stopCastDiscovery(asker: BridgeBrowsingFor) {
            line.record(.stopCastDiscovery, "\(asker)")
        }

        func stopCasting() {
            line.record(.stopCasting)
            stopCurrentCast()
        }

        func setCastEnabled(enabled: Bool) async throws {
            try await line.write(.setCastEnabled, "\(enabled)") {
                onCastEnabled(enabled)
                if !enabled { stopCurrentCast() }
            }
        }

        func setCastTranscodeFormat(
            format: BridgeCastTranscodeFormat
        )
            async throws
        {
            try await line.write(.setCastTranscodeFormat, "\(format)") {
                onCastTranscodeFormat(format)
            }
        }

        func subscribeCastPickerListsNothing()
            -> CastPickerListsNothingSubscription
        {
            let read = FakeCastListsNothing(
                line: line,
                listsNothing: receivers.value?.isEmpty
            )
            listsNothingReads.record(read)
            return read
        }

        func subscribeCastReceivers()
            -> CastReceiversSubscription
        {
            let read = FakeCastReceivers(
                line: line,
                receivers: receivers.value
            )
            receiverReads.record(read)
            return read
        }

        func castTo(deviceId: String) async throws {
            let stopsAtStart = stops.value
            try await line.write(.castTo, deviceId) {
                guard stops.value == stopsAtStart else {
                    throw BridgeError.Cancelled
                }
                try receivers.change { current in
                    guard var listed = current,
                        let index = listed.firstIndex(where: {
                            $0.receiver.id == deviceId
                        })
                    else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail: "no such Cast device"
                        )
                    }
                    for receiver in listed.indices {
                        listed[receiver].isCasting = receiver == index
                    }
                    current = listed
                    for read in receiverReads.all { read.owe(listed) }
                    oweCastPlayback(.on(device: listed[index].receiver))
                }
            }
        }

        private func stopCurrentCast() {
            stops.change { $0 += 1 }
            receivers.change { current in
                guard var listed = current,
                    let index = listed.firstIndex(where: \.isCasting)
                else { return }
                listed[index].isCasting = false
                current = listed
                for read in receiverReads.all { read.owe(listed) }
                oweCastPlayback(.local)
            }
        }

        private func oweCastPlayback(_ destination: BridgeRemotePlayback) {
            playbackValues.owe(
                BridgePlaybackValues(
                    state: .stopped,
                    volume: 1,
                    isMuted: false,
                    remote: destination,
                    failure: nil
                )
            )
        }
    }
#endif
