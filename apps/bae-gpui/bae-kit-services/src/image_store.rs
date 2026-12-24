use std::{
    collections::{BTreeMap, HashMap},
    future::Future,
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeError, BridgePictureTiles, BridgePictureTurn,
    BridgePictureTurnSignal, DecodeAdmission, ImageDecodeQueue, ImageLoader, ImageTurn, PictureFit,
};
use bae_gpui_bae_kit_store::{PendingAnswer, UnansweredCount};
use gpui::{BackgroundExecutor, Context, RenderImage, Task};
use tokio::sync::watch;

use crate::{image_content::ImageKey, ImageContent, ImageCore, PictureTileKey};

const CACHE_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone)]
pub enum ImageFailure {
    Read(BridgeError),
    Decode(String),
}

impl From<BridgeError> for ImageFailure {
    fn from(error: BridgeError) -> Self {
        Self::Read(error)
    }
}

pub type ImageResult = Result<Option<Arc<RenderImage>>, ImageFailure>;

pub struct ImageStore<H>(Arc<Store<H>>);

impl<H> Clone for ImageStore<H> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

struct Store<H> {
    core: Arc<H>,
    background: BackgroundExecutor,
    queue: ImageDecodeQueue,
    unanswered: UnansweredCount,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    cache: DecodedCache,
    loads: HashMap<ImageKey, Load>,
    next_waiter: u64,
}

struct Load {
    waiters: HashMap<u64, ImageTurn>,
    turn: Arc<BridgePictureTurnSignal>,
    admission: Arc<DecodeAdmission>,
    result: watch::Receiver<Option<ImageResult>>,
    pending: Weak<PendingAnswer>,
    task: Task<()>,
}

impl Load {
    fn update_turn(&self) {
        if let Some(turn) = self.waiters.values().max() {
            self.turn.set((*turn).into());
        }
    }
}

impl<H> ImageStore<H> {
    pub fn new(core: Arc<H>, background: BackgroundExecutor) -> Self {
        Self(Arc::new(Store {
            core,
            background,
            queue: ImageDecodeQueue::default(),
            unanswered: UnansweredCount::default(),
            state: Mutex::default(),
        }))
    }

    /// Whether both stores read the pictures of one open library.
    pub fn same_store(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    #[cfg(debug_assertions)]
    pub fn unanswered_images(&self) -> usize {
        self.0.unanswered.value()
    }

    pub fn cached_image(
        &self,
        content: &ImageContent,
        pixels: u32,
        fit: PictureFit,
    ) -> Option<Arc<RenderImage>> {
        self.0.state.lock().unwrap().cache.get(&content.key(pixels, fit))
    }

    pub fn pixel_width(points: f32, display_scale: f32) -> u32 {
        (points * display_scale).round() as u32
    }

    #[cfg(debug_assertions)]
    pub fn observe_decodes(&self, observer: impl Fn(ImageTurn) + Send + Sync + 'static) {
        self.0.queue.observe_starts(observer);
    }

    #[cfg(debug_assertions)]
    pub fn waiting_decodes(&self) -> usize {
        self.0.queue.waiting()
    }
}

impl<H> Store<H> {
    /// Decode `bytes` on a decode worker for a caller that waits for this one picture.
    async fn decode_now(
        &self,
        bytes: Vec<u8>,
        pixels: u32,
        fit: PictureFit,
        turn: BridgePictureTurn,
    ) -> Result<Arc<RenderImage>, ImageFailure> {
        let turn = BridgePictureTurnSignal::new(turn);
        let admission = Arc::<DecodeAdmission>::default();
        self.queue
            .run(turn, admission, move || ImageLoader::decode(&bytes, pixels, fit))
            .await?
            .expect("a live request admits its decode")
            .map_err(|error| ImageFailure::Decode(error.to_string()))
    }
}

impl<H: ImageCore> ImageStore<H> {
    /// Register demand before the caller gives control back to the executor.
    pub fn request(
        &self,
        content: ImageContent,
        pixels: u32,
        fit: PictureFit,
        turn: ImageTurn,
    ) -> ImageRequest<H> {
        let key = content.key(pixels, fit);
        let mut state = self.0.state.lock().unwrap();
        if let Some(image) = state.cache.get(&key) {
            return ImageRequest { answer: Answer::Cached(image), demand: None };
        }

        let id = state.next_waiter;
        state.next_waiter += 1;
        let load = state.loads.entry(key.clone()).or_insert_with(|| {
            let signal = BridgePictureTurnSignal::new(turn.into());
            let admission = Arc::<DecodeAdmission>::default();
            let (send, result) = watch::channel(None);
            let weak = Arc::downgrade(&self.0);
            let load_key = key.clone();
            let core = self.0.core.clone();
            let turn = signal.clone();
            let control = admission.clone();
            let load_admission = admission.clone();
            let task = self.0.background.spawn(async move {
                // Registration publishes the waiter, turn and work count together.
                let Some(store) = weak.upgrade() else { return };
                let registered = store
                    .state
                    .lock()
                    .unwrap()
                    .loads
                    .get(&load_key)
                    .is_some_and(|load| Arc::ptr_eq(&load.admission, &load_admission));
                drop(store);
                if !registered {
                    return;
                }
                let bytes = fetch_for_slot(&core, content, pixels, fit, turn.clone()).await;
                let Some(store) = weak.upgrade() else { return };
                let image = match bytes {
                    Ok(Some(bytes)) => {
                        match store
                            .queue
                            .run(turn, control, move || {
                                ImageLoader::decode(&bytes, pixels.max(1), fit)
                            })
                            .await
                        {
                            Ok(Some(decoded)) => decoded
                                .map(Some)
                                .map_err(|error| ImageFailure::Decode(error.to_string())),
                            Ok(None) => return,
                            Err(error) => Err(error.into()),
                        }
                    }
                    Ok(None) => Ok(None),
                    Err(error) => Err(error),
                };
                let mut state = store.state.lock().unwrap();
                // A canceled fetch may return while its replacement is already registered.
                if state
                    .loads
                    .get(&load_key)
                    .is_some_and(|load| Arc::ptr_eq(&load.admission, &load_admission))
                {
                    match &image {
                        Ok(Some(image)) => state.cache.insert(load_key.clone(), image.clone()),
                        Err(error)
                            if !matches!(
                                error,
                                ImageFailure::Read(
                                    BridgeError::Cancelled | BridgeError::ShuttingDown
                                )
                            ) =>
                        {
                            tracing::warn!(?load_key, ?error, "Could not load picture");
                        }
                        Ok(None) | Err(_) => {}
                    }
                    let completed =
                        state.loads.remove(&load_key).expect("complete registered load");
                    completed.task.detach();
                    drop(send.send_replace(Some(image)));
                }
            });
            Load {
                waiters: HashMap::new(),
                turn: signal,
                admission,
                result,
                pending: Weak::new(),
                task,
            }
        });
        load.waiters.insert(id, turn);
        load.update_turn();
        let pending = load.pending.upgrade().unwrap_or_else(|| {
            let pending = Arc::new(self.0.unanswered.begin());
            load.pending = Arc::downgrade(&pending);
            pending
        });

        ImageRequest {
            answer: Answer::InFlight(load.result.clone()),
            demand: Some(Arc::new(Demand { store: self.0.clone(), key, id, _pending: pending })),
        }
    }

    /// Decode the bytes of a picture its caller fetched itself, on a decode worker, in the turn
    /// of a picture in view.
    pub fn decode(
        &self,
        bytes: Vec<u8>,
        pixels: u32,
        fit: PictureFit,
    ) -> impl Future<Output = Result<Arc<RenderImage>, ImageFailure>> + use<H> {
        let store = self.0.clone();
        let pending = self.0.unanswered.begin();
        async move {
            let result = store.decode_now(bytes, pixels, fit, BridgePictureTurn::Visible).await;
            drop(pending);
            result
        }
    }

    pub(super) fn read_levels(
        &self,
        picture: BridgeCoverImageSource,
    ) -> impl Future<Output = Result<BridgePictureTiles, BridgeError>> + use<H> {
        let core = self.0.core.clone();
        let pending = self.0.unanswered.begin();
        async move {
            let result = core.picture_tiles(picture).await;
            drop(pending);
            result
        }
    }

    pub(super) fn read_tile(
        &self,
        picture: BridgeCoverImageSource,
        key: PictureTileKey,
    ) -> impl Future<Output = Result<Arc<RenderImage>, ImageFailure>> + use<H> {
        let store = self.0.clone();
        let pending = self.0.unanswered.begin();
        async move {
            let result = async {
                let bytes = store.core.picture_tile(picture, key.level, key.x, key.y).await?;
                // A tile is drawn at its own size.
                store
                    .decode_now(bytes, u32::MAX, PictureFit::Contain, BridgePictureTurn::Focused)
                    .await
            }
            .await;
            drop(pending);
            result
        }
    }
}

/// The bytes of `content` for a slot `pixels` wide that shows it as `fit` says. The core sizes
/// a copy by its longer side, so the copy for a slot that crops can have a short side that does
/// not fill the slot: this then asks for a copy with a longer side that is long enough.
async fn fetch_for_slot<H: ImageCore>(
    core: &Arc<H>,
    content: ImageContent,
    pixels: u32,
    fit: PictureFit,
    turn: Arc<BridgePictureTurnSignal>,
) -> Result<Option<Vec<u8>>, ImageFailure> {
    let bytes = match fetch(core, content.clone(), pixels, turn.clone()).await? {
        // The core has one size of an avatar.
        Some(bytes) if !matches!(content, ImageContent::Avatar { .. }) => bytes,
        answer => return Ok(answer),
    };
    let longer = ImageLoader::longer_copy_edge(&bytes, pixels, fit)
        .map_err(|error| ImageFailure::Decode(error.to_string()))?;
    match longer {
        Some(longer) => Ok(fetch(core, content, longer, turn).await?),
        None => Ok(Some(bytes)),
    }
}

async fn fetch<H: ImageCore>(
    core: &Arc<H>,
    content: ImageContent,
    pixels: u32,
    turn: Arc<BridgePictureTurnSignal>,
) -> Result<Option<Vec<u8>>, BridgeError> {
    use BridgeCoverImageSource::*;
    match content {
        ImageContent::Avatar { member, .. } => core.fetch_avatar_bytes(member).await,
        ImageContent::Picture(Library { image }) => {
            core.fetch_library_image_bytes(image, pixels).await
        }
        ImageContent::Picture(ReleaseImage { release_id, source }) => {
            core.fetch_release_image_bytes(release_id, source, pixels).await.map(Some)
        }
        ImageContent::Picture(Remote { image }) => {
            core.fetch_remote_image_bytes(image, pixels).await
        }
        ImageContent::Picture(source @ (Local { .. } | Embedded { .. })) => {
            core.picture(source, pixels, turn).await.map(Some)
        }
    }
}

#[derive(Clone)]
enum Answer {
    Cached(Arc<RenderImage>),
    InFlight(watch::Receiver<Option<ImageResult>>),
}

pub struct ImageRequest<H> {
    answer: Answer,
    demand: Option<Arc<Demand<H>>>,
}

impl<H> ImageRequest<H> {
    /// Keep the task in the leaf's task slot so changing content cancels
    /// the previous presentation, including a ready cache answer.
    pub fn present<T: 'static>(
        &self,
        cx: &Context<T>,
        receive: impl FnOnce(&mut T, ImageResult, &mut Context<T>) + 'static,
    ) -> Task<()>
    where
        H: 'static,
    {
        let request = Self { answer: self.answer.clone(), demand: self.demand.clone() };
        cx.spawn(async move |leaf, cx| {
            let result = request.result().await;
            if !matches!(
                result,
                Err(ImageFailure::Read(BridgeError::Cancelled | BridgeError::ShuttingDown))
            ) {
                drop(leaf.update(cx, |leaf, cx| receive(leaf, result, cx)));
            }
            drop(request);
        })
    }

    pub async fn result(&self) -> ImageResult {
        match &self.answer {
            Answer::Cached(image) => Ok(Some(image.clone())),
            Answer::InFlight(result) => {
                let mut result = result.clone();
                let answer =
                    result.wait_for(Option::is_some).await.expect("the image load answers");
                answer.as_ref().expect("the image answer is ready").clone()
            }
        }
    }

    pub fn set_turn(&self, turn: ImageTurn) {
        if let Some(demand) = &self.demand {
            let mut state = demand.store.state.lock().unwrap();
            if let Some(load) = state.loads.get_mut(&demand.key) {
                if let Some(current) = load.waiters.get_mut(&demand.id) {
                    *current = turn;
                    load.update_turn();
                }
            }
        }
    }
}

struct Demand<H> {
    store: Arc<Store<H>>,
    key: ImageKey,
    id: u64,
    _pending: Arc<PendingAnswer>,
}

impl<H> Drop for Demand<H> {
    fn drop(&mut self) {
        let cancelled = {
            let mut state = self.store.state.lock().unwrap();
            let Some(load) = state.loads.get_mut(&self.key) else { return };
            if load.waiters.remove(&self.id).is_none() {
                return;
            }
            load.update_turn();
            if load.waiters.is_empty() && load.admission.cancel_before_start() {
                state.loads.remove(&self.key)
            } else {
                None
            }
        };
        drop(cancelled);
    }
}

#[derive(Default)]
struct DecodedCache {
    entries: HashMap<ImageKey, (Arc<RenderImage>, usize, u64)>,
    oldest: BTreeMap<u64, ImageKey>,
    bytes: usize,
    tick: u64,
}

impl DecodedCache {
    fn get(&mut self, key: &ImageKey) -> Option<Arc<RenderImage>> {
        let (image, _, used) = self.entries.get_mut(key)?;
        let (_, key) = self.oldest.remove_entry(used).expect("cached image has a position");
        *used = self.tick;
        self.tick += 1;
        self.oldest.insert(*used, key);
        Some(image.clone())
    }

    fn insert(&mut self, key: ImageKey, image: Arc<RenderImage>) {
        let Some(cost) = ImageLoader::decoded_byte_cost(&image).filter(|cost| *cost <= CACHE_BYTES)
        else {
            return;
        };
        while self.bytes > CACHE_BYTES - cost {
            let (_, evicted) = self.oldest.pop_first().expect("cache exceeds its budget");
            let (_, evicted_bytes, _) = self.entries.remove(&evicted).expect("evict cached image");
            self.bytes -= evicted_bytes;
        }
        self.bytes += cost;
        self.oldest.insert(self.tick, key.clone());
        self.entries.insert(key, (image, cost, self.tick));
        self.tick += 1;
    }
}
