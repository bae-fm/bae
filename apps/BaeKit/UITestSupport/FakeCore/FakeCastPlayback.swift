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
        /// The codes each receiver asks for while a cast to it connects, in
        /// order, keyed by the receiver's id.
        private let codeRequests =
            Recorded<[String: [BridgeAirPlayCodeRequest]]>([:])
        /// The codes the person entered for those requests, in order.
        let codesEntered = CallLog<String>()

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

        func seedCodeRequests(
            _ requests: [BridgeAirPlayCodeRequest],
            of deviceId: String
        ) {
            codeRequests.change { $0[deviceId] = requests }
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

        /// Asks `prompt` for each code the receiver wants, each request on a
        /// turn of the line, then waits in the line to cast to it.
        func castTo(
            deviceId: String,
            prompt: any AirPlayCodePromptCallback
        ) async throws {
            let stopsAtStart = stops.value
            let command = UnansweredCommand.current
            for request in codeRequests.value[deviceId] ?? [] {
                try await line.waitToSend(
                    PlaybackCommand.castTo.rawValue,
                    deviceId
                )
                // The command waits for the person now, so it doesn't count,
                // as while a call of it waits in the line.
                command?.changeWaits(by: 1)
                let answer = await prompt.code(request: request)
                command?.changeWaits(by: -1)
                switch answer {
                case .entered(let code): codesEntered.record(code)
                case .cancelled: throw BridgeError.Cancelled
                }
            }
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
