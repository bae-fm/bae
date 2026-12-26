package fm.bae.app.fakecore

import fm.bae.app.OpenLibraryHandle
import fm.bae.screensubscription.AnsweringCall
import uniffi.bae_bridge_albums.BridgeAlbumsInterface
import uniffi.bae_bridge_people.BridgePeopleInterface
import uniffi.bae_bridge_playback.BridgePlaybackInterface
import uniffi.bae_bridge_playlists.BridgePlaylistsInterface
import uniffi.bae_bridge_settings.BridgeSettingsInterface
import uniffi.bae_bridge_sync.BridgeSyncInterface
import uniffi.bae_bridge_transfers.BridgeTransfersInterface
import java.lang.reflect.InvocationHandler
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Proxy
import kotlin.coroutines.Continuation
import kotlin.coroutines.CoroutineContext
import kotlin.coroutines.intrinsics.COROUTINE_SUSPENDED
import kotlin.coroutines.intrinsics.intercepted

/**
 * [receiver], whose each suspending call answers only when the test hands the answer on ([AnswerLine]). The call
 * reaches [receiver] when the app makes it, so [receiver] records it and fails a call no test fakes at once; only its
 * answer waits. A blocking call answers at once.
 */
internal fun <I : Any> AnswerLine.owing(
    type: Class<I>,
    receiver: I,
): I = type.cast(Proxy.newProxyInstance(type.classLoader, arrayOf(type), OwingCalls(this, receiver)))

/** The open library's handle and each of its areas, as the app calls them, with each suspending call owing its answer. */
internal class OwingHandle(
    private val handle: OpenLibraryHandle,
    private val line: AnswerLine,
) : OpenLibraryHandle by line.owing(OpenLibraryHandle::class.java, handle) {
    override val albumsArea: BridgeAlbumsInterface by lazy { line.owing(BridgeAlbumsInterface::class.java, handle.albumsArea) }
    override val peopleArea: BridgePeopleInterface by lazy { line.owing(BridgePeopleInterface::class.java, handle.peopleArea) }
    override val playbackArea: BridgePlaybackInterface by lazy {
        line.owing(BridgePlaybackInterface::class.java, handle.playbackArea)
    }
    override val playlistsArea: BridgePlaylistsInterface by lazy {
        line.owing(BridgePlaylistsInterface::class.java, handle.playlistsArea)
    }
    override val settingsArea: BridgeSettingsInterface by lazy {
        line.owing(BridgeSettingsInterface::class.java, handle.settingsArea)
    }
    override val transfersArea: BridgeTransfersInterface by lazy {
        line.owing(BridgeTransfersInterface::class.java, handle.transfersArea)
    }
    override val syncArea: BridgeSyncInterface by lazy { line.owing(BridgeSyncInterface::class.java, handle.syncArea) }
}

/** Whether the call's answer is a read the app pulls values from until it cancels it. */
private fun Method.opensRead() = name.startsWith("subscribe") || name == "followAddDevice"

private class OwingCalls(
    private val line: AnswerLine,
    private val receiver: Any,
) : InvocationHandler {
    override fun invoke(
        proxy: Any,
        method: Method,
        args: Array<Any?>?,
    ): Any? {
        val arguments = args ?: emptyArray()

        @Suppress("UNCHECKED_CAST")
        val caller =
            (arguments.lastOrNull() as? Continuation<Any?>)
                ?.takeIf { method.parameterTypes.last() == Continuation::class.java }
        if (caller == null) {
            val answer = invokeOnReceiver(method, arguments)
            if (answer != null && method.opensRead()) line.openReads.opened(method.name, arguments.toList(), answer)
            return answer
        }
        val owing = OwingContinuation(caller, method, arguments.dropLast(1))
        arguments[arguments.lastIndex] = owing
        try {
            val answer = invokeOnReceiver(method, arguments)
            if (answer !== COROUTINE_SUSPENDED) owing.resumeWith(Result.success(answer))
        } catch (e: Throwable) {
            // A proxy rethrows only what its interface declares, which the bindings' interfaces never do.
            owing.resumeWith(Result.failure(e))
        }
        return COROUTINE_SUSPENDED
    }

    private fun invokeOnReceiver(
        method: Method,
        arguments: Array<Any?>,
    ): Any? =
        try {
            @Suppress("SpreadOperator")
            method.invoke(receiver, *arguments)
        } catch (e: InvocationTargetException) {
            throw e.targetException
        }

    /** What the call's receiver resumes, which the line holds back until the test hands the answer on. */
    private inner class OwingContinuation(
        private val caller: Continuation<Any?>,
        private val method: Method,
        private val arguments: List<Any?>,
    ) : Continuation<Any?> {
        override val context: CoroutineContext get() = caller.context

        override fun resumeWith(result: Result<Any?>) {
            val answer = result.getOrNull()
            if (answer != null && method.opensRead()) line.openReads.opened(method.name, arguments, answer)
            // The call's name as the interface declares it: Kotlin's compiler ends the name of a method that
            // returns an inline class, such as ULong, with a dash and a hash.
            val name = method.name.substringBefore('-')
            line.owedByCall(name, arguments, caller.context[AnsweringCall]) { caller.intercepted().resumeWith(result) }
        }
    }
}
