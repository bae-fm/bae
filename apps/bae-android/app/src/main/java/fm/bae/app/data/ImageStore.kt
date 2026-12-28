package fm.bae.app.data

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.util.LruCache
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.exifinterface.media.ExifInterface
import fm.bae.app.BaeLogger
import fm.bae.app.OpenLibraryHandle
import fm.bae.fastvalues.LatestFeed
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.feed
import fm.bae.screensubscription.AnsweringCall
import fm.bae.screensubscription.UnansweredReads
import fm.bae.screensubscription.awaitAnswer
import fm.bae.screensubscription.insideAnswering
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.withContext
import uniffi.bae_bridge_shared.BridgeCoverImageSource
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeGallerySource
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType
import uniffi.bae_bridge_shared.BridgePictureFit
import uniffi.bae_bridge_shared.BridgePictureSlot
import uniffi.bae_bridge_shared.BridgePictureTurn
import java.io.ByteArrayInputStream
import kotlin.coroutines.cancellation.CancellationException

private const val TAG = "bae.ImageStore"
private val logger = BaeLogger(TAG)

/**
 * What an image slot shows, and therefore where its bytes come from. A view names
 * the content and renders whatever [ImageStore] hands back.
 */
sealed interface ImageContent {
    /** A curated library image — a release cover or an artist portrait — read by
     *  its versioned reference. */
    data class LibraryImage(
        val image: BridgeImageRef,
    ) : ImageContent

    /** One slot of a release's image strip: its cover, or one of the release's own
     *  image files. Core dispatches the read on the [BridgeGallerySource], so the
     *  UI never picks the byte source itself. */
    data class ReleaseImage(
        val releaseId: String,
        val source: BridgeGallerySource,
    ) : ImageContent

    /** A person's avatar at the version their profile names: a new picture is a new version, so a cached
     *  decode never outlives the bytes it came from. */
    data class Avatar(
        val person: String,
        val version: String,
    ) : ImageContent

    /** A picture a source shows for a person, which the pictures screen draws from its address and never stores. */
    data class SourcePicture(
        val address: String,
    ) : ImageContent

    /** The cover a catalog serves at [url] for an album the library lacks, which core fetches once and keeps. */
    data class CatalogCover(
        val url: String,
    ) : ImageContent

    /**
     * Whether a slot shows that a load of this content failed, with a tap that reads it again. A catalog cover's slot
     * shows the plain tile instead, as it does where the catalog has no cover.
     */
    val showsFailure: Boolean
        get() = this !is CatalogCover

    /** The picture the viewer zooms, as core names it for its tiles; null for an artist's image or an avatar, which
     *  no viewer zooms. */
    val tiledSource: BridgeCoverImageSource?
        get() =
            when (this) {
                is LibraryImage -> {
                    BridgeCoverImageSource.Library(image).takeIf { image.imageType == BridgeLibraryImageType.COVER }
                }

                is ReleaseImage -> {
                    BridgeCoverImageSource.ReleaseImage(releaseId, source)
                }

                is Avatar, is SourcePicture, is CatalogCover -> {
                    null
                }
            }

    /** Human-readable description for failure logs. */
    val description: String
        get() =
            when (this) {
                is LibraryImage -> "library image: ${image.imageType} ${image.id}"
                is ReleaseImage -> "release image: $releaseId"
                is Avatar -> "avatar of: $person"
                is SourcePicture -> "source picture: $address"
                is CatalogCover -> "catalog cover: $url"
            }
}

/**
 * How much of the source a decode reads.
 *
 * [Slot] takes the downsampled path, decoding the smallest power-of-two
 * reduction that still covers the slot: by the source's shorter edge for a slot
 * that crops it, by its longer edge for one that shows it whole. [Native] decodes at the
 * source's own resolution: the viewer's tiles, which core cuts at most 512
 * pixels on a side, decode this way, and a library image is read in its largest
 * copy.
 */
sealed interface DecodeSize {
    /** A slot that draws a picture, as [slot] states it to core. */
    data class Slot(
        val slot: BridgePictureSlot,
    ) : DecodeSize {
        /** A slot [pixels] wide that shows a picture as [fit] says: cropped to fill it, or whole. */
        constructor(pixels: Int, fit: BridgePictureFit) : this(BridgePictureSlot(pixels.toUInt(), fit))

        /** The part of a cache key that says for which slot the entry was
         *  decoded, so one slot's decode never serves another's. */
        val keySuffix: String get() = "${slot.pixels}-${slot.fit.name}"
    }

    data object Native : DecodeSize
}

private const val MEGABYTE = 1024 * 1024

/** What the decoded cache holds at most, in bitmap bytes, for every kind of content together. */
private const val DECODED_IMAGE_BUDGET = 64 * MEGABYTE

/** How many decodes run at once. */
private const val DECODE_WIDTH = 3

/**
 * A dispatcher that runs at most [DECODE_WIDTH] coroutines at a time, apart from
 * the threads that draw. Each open library uses a dispatcher of its own for its picture tiles.
 */
@OptIn(ExperimentalCoroutinesApi::class)
fun boundedDecodeDispatcher(): CoroutineDispatcher = Dispatchers.Default.limitedParallelism(DECODE_WIDTH)

/** Fills a stream with how far core's read of the picture a viewer shows from a source in a slot has got. */
typealias PictureReadFeed =
    (
        BridgeCoverImageSource,
        BridgePictureSlot,
        LatestStream<Double>,
        CoroutineScope,
        (BridgeException) -> Unit,
    ) -> LatestFeed

/**
 * The app's image pipeline: bytes → decode at the slot's pixel size through a bounded
 * decode queue, which starts the highest turn first → one bounded decoded cache →
 * synchronous first-frame read. One instance per open library, read from the
 * composition through [LocalImageStore]; views hold no fetch, cache, or decode logic of their own.
 *
 * What a cached decode is pinned to — its token — is the content's identity, so
 * no entry can outlive the bytes it came from: a curated image keys on its
 * version (the coven file its row names, which also moves when a file on
 * another device only is stored, so a failed read is asked again), and a release
 * file on its file id (immutable — an import mints a fresh id per file, and a
 * re-import mints new ones rather than repointing an existing row).
 */
@Suppress("LongParameterList")
class ImageStore(
    /** Bytes of a curated library image for [slot] (null: the largest copy), or
     *  null when no such image exists. Core picks the cover's browse or large
     *  copy. */
    private val fetchLibraryImageBytes: suspend (image: BridgeImageRef, slot: BridgePictureSlot?) -> ByteArray? =
        { _, _ -> null },
    /** Bytes of one of a release's image-strip slots for [slot]: a cover's copy,
     *  or a release image's preview; a size above the largest copy is the picture
     *  itself, which core downloads from the release's storage (and decrypts) when
     *  it isn't on disk here. */
    private val fetchReleaseImageBytes:
        suspend (releaseId: String, source: BridgeGallerySource, slot: BridgePictureSlot) -> ByteArray =
        { _, _, _ -> throw ImageStoreUnavailable() },
    /** Bytes of a person's avatar, or null when they have none. */
    private val fetchAvatarBytes: suspend (person: String) -> ByteArray? = { null },
    /** Bytes of the picture a source shows at an address. */
    private val fetchSourcePictureBytes: suspend (address: String) -> ByteArray = { throw ImageStoreUnavailable() },
    /** Bytes of the cover a catalog serves at an address, or null when the address serves no image. */
    private val fetchCatalogCoverBytes: suspend (url: String) -> ByteArray? = { throw ImageStoreUnavailable() },
    /** Fills a stream with how far core's read of a picture a viewer shows has got; null with no core to ask. */
    private val feedPictureRead: PictureReadFeed? = null,
    /** What the decoded cache holds at most, in bitmap bytes. */
    decodedBudget: Int = DECODED_IMAGE_BUDGET,
    /** Where fetches and decodes run. Injected so tests drive them on their own
     *  scheduler. */
    private val dispatcher: CoroutineDispatcher = Dispatchers.Default,
    /** Turns bytes into a bitmap at a size, on a thread of [dispatcher]. Injected so a
     *  test can see where decodes run. */
    private val decode: (ByteArray, DecodeSize) -> Bitmap? = ::decodeBytes,
    /** Counts each load a caller waits on until its picture is handed to the caller. */
    reads: UnansweredReads? = null,
) {
    constructor(handle: OpenLibraryHandle, reads: UnansweredReads?, dispatcher: CoroutineDispatcher) : this(
        fetchLibraryImageBytes = { image, slot -> handle.fetchLibraryImageBytes(image, slot) },
        fetchReleaseImageBytes = { releaseId, source, slot ->
            handle.fetchReleaseImageBytes(releaseId, source, slot)
        },
        fetchAvatarBytes = { handle.settingsArea.avatar(it) },
        fetchSourcePictureBytes = { handle.peopleArea.sourcePictureBytes(it) },
        fetchCatalogCoverBytes = { handle.peopleArea.fetchCatalogCoverBytes(it) },
        feedPictureRead = { source, slot, share, scope, reportBug ->
            share.feed(handle, source, slot, scope, reportBug)
        },
        dispatcher = dispatcher,
        reads = reads,
    )

    private val decoded = bitmapCache(decodedBudget)
    private val loads = SharedLoads<Bitmap?>(CoroutineScope(SupervisorJob() + dispatcher), reads)
    private val decodes = DecodeQueue(DECODE_WIDTH)

    /**
     * The already-decoded bitmap for [content] at this size, or null when it isn't
     * cached. Synchronous, so a view can draw the real art on its very first frame
     * after (re)mounting instead of flashing a placeholder while an async load
     * lands a frame later.
     *
     * This is a memory-only lookup.
     */
    fun cachedImage(
        content: ImageContent,
        size: DecodeSize.Slot,
    ): Bitmap? = decoded.get(cacheKey(content, size))

    /**
     * Decoded bitmap for [content] at [size]: the cached decode when there is one,
     * otherwise fetch the bytes, decode them off the main thread at that size, and
     * store the result. Returns null when no such image exists (a library image
     * with no bytes); a fetch failure throws, and so do bytes that aren't an
     * image this device decodes ([UnreadableImage]), rather than resolving to a
     * blank slot.
     *
     * Requests for the same content and size share one load. When the last of them
     * is cancelled, the load is cancelled too unless its decode has started: a
     * decode can't be interrupted, so the next request for it joins that decode
     * instead of starting another.
     *
     * A load's decode waits in the highest turn any of its requests asks, and [turn] may change while this one waits.
     */
    suspend fun image(
        content: ImageContent,
        size: DecodeSize.Slot,
        turn: ImageTurn = ImageTurn(),
    ): Bitmap? {
        val key = cacheKey(content, size)
        decoded.get(key)?.let { return it }
        return loads.join(key, turn) { control ->
            decoded.get(key) ?: loadImage(content, size, key, control)
        }
    }

    private suspend fun loadImage(
        content: ImageContent,
        size: DecodeSize.Slot,
        key: String,
        control: LoadControl,
    ): Bitmap? {
        val bytes = withContext(dispatcher) { fetchBytes(content, size.slot) } ?: return null
        val bitmap =
            decodes.run(control::turn) {
                control.beginDecoding()
                withContext(dispatcher) {
                    decode(bytes, size) ?: throw UnreadableImage(content.description, bytes.size)
                }
            }
        decoded.put(key, bitmap)
        return bitmap
    }

    /**
     * Fill [share] with how far core's read of [content] for [size] has got, pulled in [scope] until the returned feed
     * is cancelled. Null for content no viewer shows large, and with no core to ask.
     */
    fun followRead(
        content: ImageContent,
        size: DecodeSize.Slot,
        share: LatestStream<Double>,
        scope: CoroutineScope,
        reportBug: (BridgeException) -> Unit,
    ): LatestFeed? {
        val source = content.tiledSource ?: return null
        return feedPictureRead?.invoke(source, size.slot, share, scope, reportBug)
    }

    /**
     * The encoded bytes of [art], read across the bridge. Null when no such
     * image exists.
     *
     * Consumers that hand encoded bytes to something else — the artwork
     * `ContentProvider` streaming to a media-browse client — read them here rather
     * than opening a second path to core. Core returns the largest copy of a cover.
     */
    suspend fun imageBytes(art: ImageContent.LibraryImage) = withContext(dispatcher) { fetchBytes(art, null) }

    /**
     * Read [content]'s bytes from core for [slot]. Null when core reports no such image.
     */
    private suspend fun fetchBytes(
        content: ImageContent,
        slot: BridgePictureSlot?,
    ): ByteArray? =
        when (content) {
            is ImageContent.LibraryImage -> {
                fetchLibraryImageBytes(content.image, slot).also {
                    if (it == null) {
                        // Core handed us an image reference but its file read
                        // returned nothing — note it rather than blanking silently.
                        logger.warning("no bytes for ${content.description}")
                    }
                }
            }

            is ImageContent.ReleaseImage -> {
                val gallerySlot = checkNotNull(slot) { "a gallery read has a slot" }
                fetchReleaseImageBytes(content.releaseId, content.source, gallerySlot)
            }

            is ImageContent.Avatar -> {
                fetchAvatarBytes(content.person)
            }

            is ImageContent.SourcePicture -> {
                fetchSourcePictureBytes(content.address)
            }

            is ImageContent.CatalogCover -> {
                fetchCatalogCoverBytes(content.url).also {
                    if (it == null) logger.debug("no image is served for ${content.description}")
                }
            }
        }

    /**
     * Cache key for a decoded bitmap: its content identity plus the decode
     * resolution, so the now-playing bar's 48dp decode never serves the album
     * header's 140dp slot, and vice versa.
     */
    private fun cacheKey(
        content: ImageContent,
        size: DecodeSize.Slot,
    ): String = "${token(content)}#${size.keySuffix}"

    /** What pins a cached entry to the exact bytes it came from. */
    private fun token(content: ImageContent): String =
        when (content) {
            is ImageContent.LibraryImage -> {
                content.image.libraryToken
            }

            is ImageContent.ReleaseImage -> {
                when (val source = content.source) {
                    // A cover slot IS the release's curated cover; its version
                    // moves whenever the bytes do.
                    is BridgeGallerySource.Cover -> source.image.libraryToken

                    // A release file's bytes are immutable per id: an import mints
                    // a fresh id per file and a re-import mints new ones, so an id
                    // never comes to name different bytes.
                    is BridgeGallerySource.ReleaseFile -> "file:${source.fileId}"

                    // Likewise for an embedded picture: its bytes are immutable per id.
                    is BridgeGallerySource.EmbeddedPicture -> "embedded-picture:${source.pictureId}"
                }
            }

            // A profile names a new avatar version whenever its bytes change.
            is ImageContent.Avatar -> {
                "avatar:${content.person}:${content.version}"
            }

            // A source's address names the same picture until the source changes it; a cached decode lasts the session.
            is ImageContent.SourcePicture -> {
                "source:${content.address}"
            }

            // Core keeps one cover for an address, so the address names the bytes.
            is ImageContent.CatalogCover -> {
                "catalog-cover:${content.url}"
            }
        }

    companion object {
        /** A store that resolves nothing — for the screenshot scenes, which have no
         *  open library to read from. Every slot settles on its placeholder. */
        fun unresolved(): ImageStore = ImageStore()
    }
}

/** What a curated library image's cached entries are pinned to: its kind, its
 *  subject, and the version that moves whenever its bytes do. */
private val BridgeImageRef.libraryToken: String
    get() = "library:${imageType.name}:$id:$version"

/** Bytes core handed back for an image that the platform can't decode as one. */
class UnreadableImage(
    description: String,
    byteCount: Int,
) : Exception("$description: $byteCount bytes that aren't an image this device decodes")

/** A capability this [ImageStore] isn't wired for. */
class ImageStoreUnavailable : Exception("this ImageStore has no fetch for that content")

/**
 * The image store for the open library, provided once at the composition root. No
 * default: rendering an image outside that provider is a wiring bug, so it fails
 * loudly rather than handing out a throwaway per-call store.
 */
val LocalImageStore =
    staticCompositionLocalOf<ImageStore> {
        error("LocalImageStore not provided")
    }

/** A cache of decoded bitmaps. Cost is the bitmap's own allocation, so a budget is a
 *  real memory ceiling. */
private fun bitmapCache(maxBytes: Int) =
    object : LruCache<String, Bitmap>(maxBytes) {
        override fun sizeOf(
            key: String,
            value: Bitmap,
        ): Int = value.allocationByteCount
    }

/**
 * How far one load has come, which decides whether the last request to leave it may
 * cancel it. A load still fetching is cancelled; one whose decode has started stays.
 */
private class LoadControl {
    private var decoding = false
    private var cancelled = false

    /** What each request waiting on the load asks. */
    private val asks = mutableListOf<ImageTurn>()

    /** The turn the load had when its last request left. */
    private var lastTurn = BridgePictureTurn.VISIBLE

    /** The highest turn any waiting request asks. A load no request waits on keeps the turn it had. */
    @Synchronized
    fun turn(): BridgePictureTurn = asks.maxOfOrNull { it.asked } ?: lastTurn

    @Synchronized
    fun add(asked: ImageTurn) {
        asks.add(asked)
    }

    @Synchronized
    fun remove(asked: ImageTurn) {
        lastTurn = turn()
        asks.remove(asked)
    }

    /** The decode is about to start: throws when the load was cancelled first. */
    @Synchronized
    fun beginDecoding() {
        if (cancelled) throw CancellationException("the load was cancelled before its decode started")
        decoding = true
    }

    /** Cancel the load unless its decode has started; true when cancelled. */
    @Synchronized
    fun cancelUnlessDecoding(): Boolean {
        if (decoding) return false
        cancelled = true
        return true
    }
}

/**
 * Loads that requests for one key share. A load is forgotten when it ends, and a
 * later request finds its result in the cache or, after a failure, starts a new
 * load.
 */
private class SharedLoads<T>(
    private val scope: CoroutineScope,
    private val reads: UnansweredReads?,
) {
    private class Load<T>(
        val control: LoadControl,
        val answeringCall: AnsweringCall?,
    ) {
        lateinit var result: Deferred<T>
        var waiters = 0
    }

    private val lock = Any()
    private val loads = HashMap<String, Load<T>>()

    /** The result of the load for [key], started with [operation] when none runs. */
    suspend fun join(
        key: String,
        turn: ImageTurn,
        operation: suspend (LoadControl) -> T,
    ): T {
        val load = enter(key, turn, operation)
        try {
            return load.answeringCall.awaitAnswer { load.result.await() }
        } finally {
            leave(key, load, turn)
        }
    }

    private fun enter(
        key: String,
        turn: ImageTurn,
        operation: suspend (LoadControl) -> T,
    ): Load<T> =
        synchronized(lock) {
            val load =
                loads.getOrPut(key) {
                    Load<T>(LoadControl(), reads?.newCall()).also { created ->
                        created.result =
                            scope.async(start = CoroutineStart.LAZY) {
                                try {
                                    created.answeringCall.insideAnswering { operation(created.control) }
                                } finally {
                                    ended(key, created)
                                }
                            }
                    }
                }
            load.waiters++
            load.control.add(turn)
            load
        }

    private fun ended(
        key: String,
        load: Load<T>,
    ) = synchronized(lock) {
        if (loads[key] === load) loads.remove(key)
    }

    /** The request's wait is over, with its answer or cancelled. The last request to
     *  leave cancels the load, unless its decode has started. */
    private fun leave(
        key: String,
        load: Load<T>,
        turn: ImageTurn,
    ) = synchronized(lock) {
        load.control.remove(turn)
        load.waiters--
        if (load.waiters == 0 && load.control.cancelUnlessDecoding()) {
            if (loads[key] === load) loads.remove(key)
            load.result.cancel()
        }
    }
}

/**
 * Decode [bytes] to a bitmap at [size], with the source's EXIF orientation
 * applied. Returns null when the bytes aren't an image the platform decodes.
 *
 * Runs on the caller's thread — [ImageStore] only calls it off the main one.
 */
fun decodeBytes(
    bytes: ByteArray,
    size: DecodeSize,
): Bitmap? =
    decodeSampled(
        size = size,
        decode = { options -> BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options) },
        exif = { ExifInterface(ByteArrayInputStream(bytes)) },
    )

/**
 * The two-pass decode both sources take: [decode] with a bounds-only pass to
 * learn the source's dimensions, then again with the downsample options [size]
 * calls for, and finally the orientation [exif] records. Null when the bounds
 * pass reports no image, or the platform declines the second pass.
 *
 * [exif] is read only once there is a bitmap to orient, so an undecodable source
 * is never parsed twice.
 */
private fun decodeSampled(
    size: DecodeSize,
    decode: (BitmapFactory.Options) -> Bitmap?,
    exif: () -> ExifInterface,
): Bitmap? {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    decode(bounds)
    val bitmap = decodeOptions(bounds, size)?.let(decode)
    return bitmap?.let { oriented(it, exif()) }
}

/**
 * Decode options that downsample [bounds] toward [size], or null when the bounds
 * pass reported no image (unreadable, or not a format the platform decodes).
 */
private fun decodeOptions(
    bounds: BitmapFactory.Options,
    size: DecodeSize,
): BitmapFactory.Options? {
    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
    return BitmapFactory.Options().apply {
        inSampleSize = sampleSize(bounds.outWidth, bounds.outHeight, size)
        inPreferredConfig = Bitmap.Config.ARGB_8888
    }
}

/**
 * The power-of-two downsample factor for decoding a [width] × [height] source at
 * [size]: the largest factor that keeps the edge the slot bounds, the shorter
 * one for a cropping slot and the longer one for a slot that shows the whole
 * picture, at or above the slot's pixels, so the decode is the cheapest one that
 * still fills the slot. Native decodes, and slots of no pixels (measured before
 * layout gave them bounds), read the source at full resolution.
 */
fun sampleSize(
    width: Int,
    height: Int,
    size: DecodeSize,
): Int {
    val slot = (size as? DecodeSize.Slot)?.slot
    if (slot == null || slot.pixels == 0u) return 1
    val target = slot.pixels.toInt()
    val boundedEdge =
        when (slot.fit) {
            BridgePictureFit.COVER -> minOf(width, height)
            BridgePictureFit.CONTAIN -> maxOf(width, height)
        }
    var sample = 1
    while (boundedEdge / (sample * 2) >= target) {
        sample *= 2
    }
    return sample
}

/**
 * [bitmap] rotated and flipped to the upright orientation [exif] records. Scans
 * and booklet photos are real-world JPEGs, so their pixels are often stored
 * sideways with the camera's orientation tag saying so. Returns the input
 * unchanged when it is already upright.
 */
private fun oriented(
    bitmap: Bitmap,
    exif: ExifInterface,
): Bitmap {
    val orientation =
        exif.getAttributeInt(
            ExifInterface.TAG_ORIENTATION,
            ExifInterface.ORIENTATION_NORMAL,
        )
    val upright = uprightTransform(orientation) ?: return bitmap
    val rotated =
        Bitmap.createBitmap(bitmap, 0, 0, bitmap.width, bitmap.height, upright.matrix(), true)
    if (rotated !== bitmap) {
        bitmap.recycle()
    }
    return rotated
}

private const val QUARTER_TURN_DEGREES = 90f
private const val HALF_TURN_DEGREES = 180f
private const val THREE_QUARTER_TURN_DEGREES = 270f

/** What brings a stored image upright: a clockwise rotation, then a mirroring
 *  across the vertical axis for the orientations whose pixels are flipped too. A
 *  vertical flip is that same mirroring about the half-turned image. */
private data class Upright(
    val degrees: Float,
    val mirrored: Boolean,
) {
    fun matrix(): Matrix =
        Matrix().apply {
            postRotate(degrees)
            if (mirrored) {
                postScale(-1f, 1f)
            }
        }
}

/** How the pixels an [orientation] tag describes must be transformed to sit
 *  upright, or null when they already do (normal, or a tag nothing recognizes). */
private fun uprightTransform(orientation: Int): Upright? =
    when (orientation) {
        ExifInterface.ORIENTATION_ROTATE_90 -> Upright(QUARTER_TURN_DEGREES, mirrored = false)
        ExifInterface.ORIENTATION_ROTATE_180 -> Upright(HALF_TURN_DEGREES, mirrored = false)
        ExifInterface.ORIENTATION_ROTATE_270 -> Upright(THREE_QUARTER_TURN_DEGREES, mirrored = false)
        ExifInterface.ORIENTATION_FLIP_HORIZONTAL -> Upright(0f, mirrored = true)
        ExifInterface.ORIENTATION_FLIP_VERTICAL -> Upright(HALF_TURN_DEGREES, mirrored = true)
        ExifInterface.ORIENTATION_TRANSPOSE -> Upright(QUARTER_TURN_DEGREES, mirrored = true)
        ExifInterface.ORIENTATION_TRANSVERSE -> Upright(THREE_QUARTER_TURN_DEGREES, mirrored = true)
        else -> null
    }
