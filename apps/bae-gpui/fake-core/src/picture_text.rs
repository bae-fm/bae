use std::sync::Mutex;

use bae_gpui_bae_kit::BridgeArtworkUnreadable;
use bae_gpui_services::artwork::{GrayImage, PictureTextReader, ReadLine};

type Lines = Result<Vec<ReadLine>, BridgeArtworkUnreadable>;
type Answer = Box<dyn Fn(u32, u32) -> Lines + Send>;

/// A recognizer that loads no models: it answers what the test set for a raster's size, or no
/// text, and records the size of each raster it was asked to read.
#[derive(Default)]
pub struct FakePictureText {
    answer: Mutex<Option<Answer>>,
    rasters: Mutex<Vec<(u32, u32)>>,
}

impl FakePictureText {
    /// Answer each read with what `answer` gives for the raster's width and height.
    pub fn answer(&self, answer: impl Fn(u32, u32) -> Lines + Send + 'static) {
        *self.answer.lock().unwrap() = Some(Box::new(answer));
    }

    /// The width and height of each raster read so far.
    pub fn rasters(&self) -> Vec<(u32, u32)> {
        self.rasters.lock().unwrap().clone()
    }
}

impl PictureTextReader for FakePictureText {
    fn read_picture_text(&self, raster: &GrayImage) -> Lines {
        let (width, height) = raster.dimensions();
        self.rasters.lock().unwrap().push((width, height));
        match self.answer.lock().unwrap().as_ref() {
            Some(answer) => answer(width, height),
            None => Ok(Vec::new()),
        }
    }
}
