package fm.bae.app.ui.components

import android.content.Context
import android.graphics.ImageFormat
import android.util.Size
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.core.resolutionselector.AspectRatioStrategy
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import com.google.common.util.concurrent.ListenableFuture
import fm.bae.app.BaeLogger
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout
import java.util.concurrent.ExecutorService

private const val TAG = "AndroidQRScanner"
private const val NANOS_PER_MILLI = 1_000_000L
private const val SUMMARY_INTERVAL_NANOS = 1_000 * NANOS_PER_MILLI

/**
 * The scan screen: [camera] fills it and the overlay sits at its foot. [camera] calls the function it is given
 * with each code it reads; the screen passes the first of them on to [onScanned]. The default is the device's
 * camera, and a shot passes a stand-in for the picture.
 */
@Composable
fun AndroidQRScanner(
    onScanned: (String) -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    instructions: String? = stringResource(R.string.qr_scanner_instructions),
    camera: @Composable (onRead: (String) -> Unit) -> Unit = { QRCameraPreview(it) },
) {
    // The camera view is built once, so its callback reads the latest
    // onScanned and the remembered flag rather than the first composition's.
    val currentOnScanned by rememberUpdatedState(onScanned)
    var scanned by remember { mutableStateOf(false) }

    Box(modifier = modifier.fillMaxSize().countsLayout("AndroidQRScanner")) {
        camera {
            if (!scanned) {
                scanned = true
                currentOnScanned(it)
            }
        }
        AndroidQRScannerOverlay(
            modifier = Modifier.align(Alignment.BottomCenter),
            instructions = instructions,
            onDismiss = onDismiss,
        )
    }
}

/** The device's back camera, which reads QR codes from its frames. */
@Composable
private fun QRCameraPreview(onRead: (String) -> Unit) {
    val context = LocalContext.current
    val bugs = LocalBugReports.current
    val cameraProviderFuture = remember { ProcessCameraProvider.getInstance(context) }
    val currentOnRead by rememberUpdatedState(onRead)
    // ZXing decodes synchronously, so frames are analyzed off the main thread;
    // only that thread touches the decoder.
    val analysisExecutor =
        remember {
            java.util.concurrent.Executors
                .newSingleThreadExecutor()
        }
    val decoder = remember { QrFrameDecoder() }

    AndroidView(
        factory = { ctx ->
            createQRPreviewView(
                context = ctx,
                cameraProviderFuture = cameraProviderFuture,
                analysisExecutor = analysisExecutor,
                decoder = decoder,
            ) { currentOnRead(it) }
        },
        modifier = Modifier.fillMaxSize().countsLayout("QRCameraPreview"),
    )

    DisposableEffect(Unit) {
        onDispose {
            // A failure here is a bug that leaves the camera bound: unbindAll()
            // throws only off the main thread, and a provider that failed to
            // start already failed the camera view's own get().
            try {
                cameraProviderFuture.get().unbindAll()
            } catch (e: Exception) {
                bugs.report("unbind the QR scanner's camera", e)
            }
            analysisExecutor.shutdown()
        }
    }
}

private fun createQRPreviewView(
    context: Context,
    cameraProviderFuture: ListenableFuture<ProcessCameraProvider>,
    analysisExecutor: ExecutorService,
    decoder: QrFrameDecoder,
    onScanned: (String) -> Unit,
): PreviewView {
    val previewView = PreviewView(context)
    val mainExecutor = ContextCompat.getMainExecutor(context)
    val logger = BaeLogger(TAG)

    cameraProviderFuture.addListener({
        val cameraProvider = cameraProviderFuture.get()
        val preview = Preview.Builder().build().also { it.surfaceProvider = previewView.surfaceProvider }
        val analyzer =
            ImageAnalysis
                .Builder()
                // The bound size is a sensor output size, landscape whatever
                // the phone's rotation.
                .setResolutionSelector(
                    ResolutionSelector
                        .Builder()
                        .setAspectRatioStrategy(AspectRatioStrategy.RATIO_16_9_FALLBACK_AUTO_STRATEGY)
                        .setResolutionStrategy(
                            ResolutionStrategy(
                                Size(QR_ANALYSIS_WIDTH, QR_ANALYSIS_HEIGHT),
                                ResolutionStrategy.FALLBACK_RULE_CLOSEST_LOWER_THEN_HIGHER,
                            ),
                        ).build(),
                ).setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                .build()
                .also { analysis ->
                    val tally = QrFrameTally(logger)
                    analysis.setAnalyzer(analysisExecutor) { imageProxy ->
                        tally.start(imageProxy)
                        val outcome = decoder.analyze(imageProxy)
                        tally.record(outcome)
                        when (outcome) {
                            // onScanned touches Compose state, so run it on main.
                            is QrFrameOutcome.Found -> {
                                mainExecutor.execute { onScanned(outcome.text) }
                            }

                            QrFrameOutcome.NotFound, QrFrameOutcome.Unreadable -> {}

                            is QrFrameOutcome.Failed -> {
                                logger.warning("QR analyzer failed to decode frame", outcome.error)
                            }
                        }
                    }
                }
        cameraProvider.unbindAll()
        cameraProvider.bindToLifecycle(
            context as androidx.lifecycle.LifecycleOwner,
            CameraSelector.DEFAULT_BACK_CAMERA,
            preview,
            analyzer,
        )
    }, mainExecutor)

    return previewView
}

/**
 * Logs the frames the camera delivers: their shape once, when the first
 * arrives, and what they came to once a second after that, so a scan that
 * never reads a code shows what the decoder was given. Runs on the analyzer's
 * thread only.
 */
private class QrFrameTally(
    private val logger: BaeLogger,
) {
    private var started = false
    private var windowStart = 0L
    private var found = 0
    private var notFound = 0
    private var unreadable = 0
    private var failed = 0

    fun start(imageProxy: ImageProxy) {
        if (started) return
        started = true
        windowStart = System.nanoTime()
        val luma = imageProxy.planes[0]
        logger.info(
            "QR analysis frames: ${imageProxy.width}x${imageProxy.height}, " +
                "rotation ${imageProxy.imageInfo.rotationDegrees}, " +
                "format ${imageProxy.format}" +
                (if (imageProxy.format == ImageFormat.YUV_420_888) " (YUV_420_888)" else "") +
                ", luma row stride ${luma.rowStride}, pixel stride ${luma.pixelStride}",
        )
    }

    fun record(outcome: QrFrameOutcome) {
        when (outcome) {
            is QrFrameOutcome.Found -> found++
            QrFrameOutcome.NotFound -> notFound++
            QrFrameOutcome.Unreadable -> unreadable++
            is QrFrameOutcome.Failed -> failed++
        }
        val elapsed = System.nanoTime() - windowStart
        if (outcome is QrFrameOutcome.Found || elapsed >= SUMMARY_INTERVAL_NANOS) {
            logger.info(
                "QR frames in ${elapsed / NANOS_PER_MILLI} ms: ${found + notFound + unreadable + failed} analysed, " +
                    "$found read, $notFound without a code, $unreadable unreadable, $failed failed",
            )
            windowStart += elapsed
            found = 0
            notFound = 0
            unreadable = 0
            failed = 0
        }
    }
}

@Composable
private fun AndroidQRScannerOverlay(
    modifier: Modifier,
    instructions: String?,
    onDismiss: () -> Unit,
) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = modifier.padding(ThemeSpace.page).countsLayout("AndroidQRScannerOverlay"),
    ) {
        if (instructions != null) {
            Text(
                text = instructions,
                style = ThemeText.detail.style.copy(textAlign = TextAlign.Center),
                color = BaeTheme.colors.onFill,
                modifier =
                    Modifier
                        .background(BaeTheme.colors.scrim, RoundedCornerShape(ThemeRadius.control))
                        .padding(ThemeSpace.related),
            )
        }
        AndroidButton(onClick = onDismiss, modifier = Modifier.padding(top = ThemeSpace.edge)) {
            Text(stringResource(R.string.cancel))
        }
    }
}
