package fm.bae.app

import androidx.compose.runtime.staticCompositionLocalOf
import fm.bae.app.uitest.coreUndeliveredChanges
import fm.bae.app.uitest.coreWorks
import fm.bae.screensubscription.UnansweredReads
import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeList
import uniffi.bae_bridge.ListCountSubscription
import uniffi.bae_bridge.ListViewSubscription
import uniffi.bae_bridge_people.BridgePeopleInterface
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.PeopleListCountSubscription
import uniffi.bae_bridge_people.PeopleListViewSubscription
import uniffi.bae_bridge_people.PersonShownTextSubscription
import uniffi.bae_bridge_playback.BridgePlaybackInterface
import uniffi.bae_bridge_playlists.BridgePlaylistsInterface
import uniffi.bae_bridge_search.BridgeSearch
import uniffi.bae_bridge_search.BridgeTopPlayable
import uniffi.bae_bridge_search.LibrarySearchSubscription
import uniffi.bae_bridge_settings.AddDeviceStatusSubscription
import uniffi.bae_bridge_settings.AdminChangesSubscription
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeSettingsInterface
import uniffi.bae_bridge_settings.BridgeStoreKeyState
import uniffi.bae_bridge_settings.MemberSubscription
import uniffi.bae_bridge_settings.OpenInviteSubscription
import uniffi.bae_bridge_shared.BridgePreviewTarget
import uniffi.bae_bridge_sync.BridgeSyncInterface
import uniffi.bae_bridge_transfers.BridgeTransfersInterface
import java.lang.reflect.InvocationHandler
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Proxy
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger
import kotlin.coroutines.Continuation
import kotlin.coroutines.CoroutineContext
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.intrinsics.COROUTINE_SUSPENDED
import kotlin.coroutines.intrinsics.intercepted
import kotlin.coroutines.resumeWithException
import uniffi.bae_bridge_search.NoHandle as SearchNoHandle

/**
 * What the app waits for core to answer: the reads it asked for that have not answered, the calls on an open
 * library's handle that have not returned, and the changes of the open library's live queries that core has not
 * delivered to the reads that pull them. [reads] also counts the saves of the app's own files. A debug build keeps one
 * for the run ([fm.bae.app.session.BaeApp.coreWaits]), and an interaction test waits until the app waits for nothing;
 * a release build keeps none.
 */
class CoreWaits(
    val changes: UndeliveredChanges = UndeliveredChanges(),
) {
    /** The reads, which each scope that reads carries in its coroutine context. */
    val reads = UnansweredReads()
    val calls = BridgeCallsInFlight()
    val lifecycle = LifecycleCallsInFlight()

    /** Whether the app waits for no answer from core. */
    val isEmpty: Boolean get() = reads.count == 0 && calls.count == 0 && changes.none && lifecycle.running.isEmpty()

    /**
     * Hands on the held answer of the read or call the app opened first ([UnansweredReads.releaseAnswer]), and returns
     * whether it did. It hands on none while anything may still change what the app takes next: while core works on
     * something that will change what an open library shows, while the app runs a call on core or lists, opens, closes
     * or removes a library, or while a one-shot call has yet to answer. The values then reach the app in the same order
     * in every run, however long core and the calls take.
     */
    fun releaseHeld(): Boolean =
        changes.coreIdle &&
            calls.count == 0 &&
            lifecycle.running.isEmpty() &&
            reads.unansweredCallWaits.isEmpty() &&
            reads.releaseAnswer()

    override fun toString(): String {
        val unanswered = "${reads.count} reads unanswered, calls: ${calls.running}"
        return "$unanswered, undelivered: $changes, lifecycle: ${lifecycle.running}"
    }
}

/**
 * The app's own calls into core that list, open, close and remove libraries, which run on no open library's handle,
 * from the call's start until it returns.
 */
class LifecycleCallsInFlight {
    private val named = RunningNames()

    /** The name of each call that runs now, as many times as it runs. */
    val running: List<String> get() = named.running

    internal suspend fun <T> whileRunning(
        call: String,
        run: suspend () -> T,
    ): T {
        named.started(call)
        try {
            return run()
        } finally {
            named.ended(call)
        }
    }
}

/** The names of the calls that run now, each as many times as it runs. */
private class RunningNames {
    private val byName = ConcurrentHashMap<String, Int>()

    val running: List<String>
        get() = byName.flatMap { (name, calls) -> List(calls) { name } }.sorted()

    fun started(call: String) {
        byName.merge(call, 1, Int::plus)
    }

    fun ended(call: String) {
        byName.computeIfPresent(call) { _, calls -> (calls - 1).takeIf { it > 0 } }
    }
}

/** Runs [run] counted in these waits as the app's [call] while it runs; just runs it when the build keeps none. */
suspend fun <T> CoreWaits?.during(
    call: String,
    run: suspend () -> T,
): T = if (this == null) run() else lifecycle.whileRunning(call, run)

/**
 * The open library [handle] as its session holds it, with its calls and its undelivered changes counted in these waits
 * until the session closes it; with nothing counted when the build keeps none.
 */
fun CoreWaits?.counting(handle: AppHandle): OpenLibraryHandle =
    this?.changes?.following(handle, calls.counting(BridgeLibraryHandle(handle))) ?: BridgeLibraryHandle(handle)

/** The coroutine context that counts a scope's reads in these waits: an empty one when the build keeps none. */
val CoreWaits?.readsContext: CoroutineContext get() = this?.reads ?: EmptyCoroutineContext

/**
 * The app's [CoreWaits], provided at the app root in a debug build: each screen scope carries its reads. None in a
 * release build, or where no root provides one.
 */
val LocalCoreWaits = staticCompositionLocalOf<CoreWaits?> { null }

/**
 * The changes of the open libraries' live queries that core has not delivered to the reads that pull them, with the
 * changes playback has yet to write: a write's call returns before core runs the queries it changed, a playback call
 * returns before playback writes what it asked for, and a screen shows a change only once its query's result reaches
 * its read. Core counts them in a debug build ([coreUndeliveredChanges]), and counts apart the ones it still works on
 * without the app ([coreWorks]).
 */
class UndeliveredChanges(
    private val undelivered: (AppHandle) -> ULong = ::coreUndeliveredChanges,
    private val works: (AppHandle) -> ULong = ::coreWorks,
) {
    /** Each library a session holds open, from its open until the session closes its handle. */
    private val libraries = mutableListOf<AppHandle>()

    /** Whether core has delivered every change of every open library. */
    val none: Boolean
        @Synchronized get() = libraries.all { undelivered(it) == 0uL }

    /** Whether core works on nothing that will change what an open library shows: what is left waits for the app. */
    val coreIdle: Boolean
        @Synchronized get() = libraries.all { works(it) == 0uL }

    /**
     * [counted], the handle of [library] as its session holds it, with [library]'s changes counted here until the
     * session closes [counted]. Core can't count a closed library's changes, so the count ends before the close.
     */
    fun following(
        library: AppHandle,
        counted: OpenLibraryHandle,
    ): OpenLibraryHandle {
        synchronized(this) { libraries += library }
        return object : OpenLibraryHandle by counted {
            override fun close() {
                synchronized(this@UndeliveredChanges) { libraries -= library }
                counted.close()
            }
        }
    }

    @Synchronized
    override fun toString(): String =
        libraries.joinToString(prefix = "[", postfix = "]") { "core works ${works(it)} of ${undelivered(it)}" }
}

/** The calls on an open library's handle that have not returned yet. */
class BridgeCallsInFlight {
    private val total = AtomicInteger()
    private val named = RunningNames()

    /** How many calls run now. */
    val count: Int get() = total.get()

    /** The name of each call that runs now, as many times as it runs, for a test to say what it waited on. */
    val running: List<String> get() = named.running

    /**
     * [handle], with each call on it counted while it runs: a suspending call until it resumes its caller, any other
     * until it returns.
     */
    fun counting(handle: OpenLibraryHandle): OpenLibraryHandle =
        CountedHandle(
            handle,
            Proxy.newProxyInstance(
                OpenLibraryHandle::class.java.classLoader,
                arrayOf(OpenLibraryHandle::class.java),
                CountingCalls(handle),
            ) as OpenLibraryHandle,
        )

    /**
     * The proxy's calls, and the calls that throw a [uniffi.bae_bridge_shared.BridgeException] before they return,
     * which run here: a proxy rethrows only what its interface declares, and the bindings' interface declares nothing.
     */
    private inner class CountedHandle(
        private val handle: OpenLibraryHandle,
        proxy: OpenLibraryHandle,
    ) : OpenLibraryHandle by proxy {
        override fun closeLibrary(closing: BridgeLibraryClosing?) {
            whileRunning("closeLibrary") { handle.closeLibrary(closing) }
        }

        override fun subscribeListView(
            list: BridgeList,
            first: ULong,
            last: ULong,
        ): ListViewSubscription = whileRunning("subscribeListView") { handle.subscribeListView(list, first, last) }

        override fun subscribeListCount(list: BridgeList): ListCountSubscription =
            whileRunning("subscribeListCount") { handle.subscribeListCount(list) }

        override val peopleArea: BridgePeopleInterface by lazy {
            val people = handle.peopleArea
            val counted =
                Proxy.newProxyInstance(
                    BridgePeopleInterface::class.java.classLoader,
                    arrayOf(BridgePeopleInterface::class.java),
                    CountingCalls(people),
                ) as BridgePeopleInterface
            object : BridgePeopleInterface by counted {
                // These calls can throw a bridge error before they return.
                override fun subscribePersonShownText(
                    personId: String,
                    deviceLanguage: String,
                ): PersonShownTextSubscription =
                    whileRunning("subscribePersonShownText") {
                        people.subscribePersonShownText(personId, deviceLanguage)
                    }

                override fun subscribeListView(
                    list: BridgePeopleList,
                    first: ULong,
                    last: ULong,
                ): PeopleListViewSubscription =
                    whileRunning("subscribeListView") {
                        people.subscribeListView(list, first, last)
                    }

                override fun subscribeListCount(list: BridgePeopleList): PeopleListCountSubscription =
                    whileRunning("subscribeListCount") { people.subscribeListCount(list) }
            }
        }

        override val playbackArea: BridgePlaybackInterface by lazy {
            val playback = handle.playbackArea
            val counted =
                Proxy.newProxyInstance(
                    BridgePlaybackInterface::class.java.classLoader,
                    arrayOf(BridgePlaybackInterface::class.java),
                    CountingCalls(playback),
                ) as BridgePlaybackInterface
            object : BridgePlaybackInterface by counted {
                // This call can throw a bridge error before it returns.
                override fun previewPlay(target: BridgePreviewTarget) {
                    whileRunning("previewPlay") { playback.previewPlay(target) }
                }
            }
        }

        override val playlistsArea: BridgePlaylistsInterface by lazy {
            Proxy.newProxyInstance(
                BridgePlaylistsInterface::class.java.classLoader,
                arrayOf(BridgePlaylistsInterface::class.java),
                CountingCalls(handle.playlistsArea),
            ) as BridgePlaylistsInterface
        }

        override val transfersArea: BridgeTransfersInterface by lazy {
            Proxy.newProxyInstance(
                BridgeTransfersInterface::class.java.classLoader,
                arrayOf(BridgeTransfersInterface::class.java),
                CountingCalls(handle.transfersArea),
            ) as BridgeTransfersInterface
        }

        override val syncArea: BridgeSyncInterface by lazy {
            Proxy.newProxyInstance(
                BridgeSyncInterface::class.java.classLoader,
                arrayOf(BridgeSyncInterface::class.java),
                CountingCalls(handle.syncArea),
            ) as BridgeSyncInterface
        }

        override val settingsArea: BridgeSettingsInterface by lazy {
            val settings = handle.settingsArea
            val counted =
                Proxy.newProxyInstance(
                    BridgeSettingsInterface::class.java.classLoader,
                    arrayOf(BridgeSettingsInterface::class.java),
                    CountingCalls(settings),
                ) as BridgeSettingsInterface
            object : BridgeSettingsInterface by counted {
                // These calls can throw a bridge error before they return.
                override fun storeKeyState(): BridgeStoreKeyState =
                    whileRunning("storeKeyState") {
                        settings.storeKeyState()
                    }

                override fun followAddDevice(pairing: String): AddDeviceStatusSubscription =
                    whileRunning("followAddDevice") { settings.followAddDevice(pairing) }

                override fun subscribeAdminChanges(place: BridgeAdminChangePlace): AdminChangesSubscription =
                    whileRunning("subscribeAdminChanges") { settings.subscribeAdminChanges(place) }

                override fun subscribeInvite(invite: String): OpenInviteSubscription =
                    whileRunning("subscribeInvite") { settings.subscribeInvite(invite) }

                override fun subscribeWaitingJoinRequest(closed: List<String>): OpenInviteSubscription =
                    whileRunning("subscribeWaitingJoinRequest") { settings.subscribeWaitingJoinRequest(closed) }

                override fun subscribeMember(member: String): MemberSubscription =
                    whileRunning("subscribeMember") { settings.subscribeMember(member) }
            }
        }

        override fun search(): BridgeSearch {
            val search = whileRunning("search") { handle.search() }
            return object : BridgeSearch(SearchNoHandle) {
                override fun subscribeLibrarySearch(): LibrarySearchSubscription =
                    whileRunning("subscribeLibrarySearch") { search.subscribeLibrarySearch() }

                override suspend fun readSearchTopPlayable(query: String): BridgeTopPlayable? =
                    whileRunning("readSearchTopPlayable") { search.readSearchTopPlayable(query) }

                override fun destroy() {
                    super.destroy()
                    search.destroy()
                }
            }
        }

        private inline fun <T> whileRunning(
            call: String,
            run: () -> T,
        ): T {
            started(call)
            try {
                return run()
            } finally {
                ended(call)
            }
        }
    }

    private fun started(call: String) {
        total.incrementAndGet()
        named.started(call)
    }

    private fun ended(call: String) {
        named.ended(call)
        check(total.decrementAndGet() >= 0) { "a bridge call ended that never started" }
    }

    /**
     * Runs each call on [receiver] between [started] and [ended]. A suspending function's last argument is its
     * caller's continuation. The handler hands [receiver] one that ends the count before it resumes the caller.
     */
    private inner class CountingCalls(
        private val receiver: Any,
    ) : InvocationHandler {
        override fun invoke(
            proxy: Any,
            method: Method,
            args: Array<Any?>?,
        ): Any? {
            val call = method.name
            val arguments = args ?: emptyArray()

            @Suppress("UNCHECKED_CAST")
            val caller =
                (arguments.lastOrNull() as? Continuation<Any?>)
                    ?.takeIf { method.parameterTypes.last() == Continuation::class.java }
            if (caller != null) arguments[arguments.lastIndex] = EndingContinuation(caller, call)
            started(call)
            val result =
                try {
                    // Method.invoke takes its arguments as varargs; only a debug build makes the spread's copy.
                    @Suppress("SpreadOperator")
                    method.invoke(receiver, *arguments)
                } catch (e: InvocationTargetException) {
                    ended(call)
                    // A proxy would wrap the bridge's error, which its interface doesn't declare, so a suspending
                    // call's error reaches its caller through the caller's continuation.
                    if (caller == null) throw e.targetException
                    caller.intercepted().resumeWithException(e.targetException)
                    return COROUTINE_SUSPENDED
                }
            // A suspending call that returned at once never resumes the continuation it was handed.
            if (caller == null || result !== COROUTINE_SUSPENDED) ended(call)
            return result
        }
    }

    private inner class EndingContinuation(
        private val caller: Continuation<Any?>,
        private val call: String,
    ) : Continuation<Any?> {
        override val context: CoroutineContext get() = caller.context

        override fun resumeWith(result: Result<Any?>) {
            ended(call)
            caller.resumeWith(result)
        }
    }
}
