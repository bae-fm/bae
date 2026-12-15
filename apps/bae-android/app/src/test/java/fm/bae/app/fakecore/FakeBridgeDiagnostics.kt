package fm.bae.app.fakecore

import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeTelemetryEvent
import uniffi.bae_bridge.NoHandle

/** The telemetry sink of an app over a fake core: an event goes nowhere. */
internal class FakeBridgeDiagnostics : BridgeDiagnostics(NoHandle) {
    override fun event(event: BridgeTelemetryEvent) {}

    override fun close() {}
}
