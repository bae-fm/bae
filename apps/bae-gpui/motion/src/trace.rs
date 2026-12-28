use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 2;
pub type Nanoseconds = u64;

#[derive(Debug, Serialize, Deserialize)]
pub struct Trace {
    pub version: u32,
    pub scene: String,
    pub lost_records: u64,
    pub completed: bool,
    pub issues: Vec<String>,
    pub modes: Vec<OutputMode>,
    pub actions: Vec<Action>,
    pub draws: Vec<Draw>,
    pub attempts: Vec<Attempt>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct OutputMode {
    pub output: u64,
    pub rate: RefreshRate,
    pub hardware: bool,
    pub fixed: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RefreshRate {
    Hz60,
    Hz120,
    Hz60Div1001,
    Hz120Div1001,
}

impl RefreshRate {
    pub fn hz(self) -> f64 {
        match self {
            Self::Hz60 => 60.0,
            Self::Hz120 => 120.0,
            Self::Hz60Div1001 => 60_000.0 / 1001.0,
            Self::Hz120Div1001 => 120_000.0 / 1001.0,
        }
    }

    pub fn period_ns(self) -> f64 {
        1_000_000_000.0 / self.hz()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Action {
    pub name: String,
    pub rate: RefreshRate,
    pub baseline_draw: Option<u64>,
    pub changes: Vec<Change>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Change {
    pub slot: u32,
    pub due_ns: Nanoseconds,
    pub dispatch: Option<Dispatch>,
}

/// The input that the recorder sent for a change.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Dispatch {
    pub at_ns: Nanoseconds,
    /// The pose that the change's draw should paint.
    pub pose: Pose,
    /// The frame request that the input arrived in.
    pub request: u64,
    /// The first draw of that frame request.
    pub draw: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    pub revision: u64,
    pub logical_width: u32,
    pub logical_height: u32,
    pub output: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Draw {
    pub id: u64,
    pub request: Option<u64>,
    pub pose: Option<Pose>,
    pub start_ns: Nanoseconds,
    pub end_ns: Nanoseconds,
    pub phases: Option<DrawPhases>,
    pub dirty_ns: Option<Nanoseconds>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DrawPhases {
    pub layout_ns: Nanoseconds,
    pub prepaint_ns: Nanoseconds,
    pub paint_ns: Nanoseconds,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Attempt {
    pub id: u64,
    pub draw: Option<u64>,
    pub request: Option<Request>,
    pub start_ns: Nanoseconds,
    pub end_ns: Nanoseconds,
    pub generation: Option<u64>,
    pub outcome: Submission,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub signal_ns: Option<Nanoseconds>,
    pub callback_ns: Nanoseconds,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Submission {
    Skipped,
    Failed,
    Submitted(Feedback),
    Unknown,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Feedback {
    Pending,
    Unsupported,
    Discarded,
    Delivered(Delivery),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Delivery {
    pub output: u64,
    pub clock: u64,
    pub timestamp_ns: Nanoseconds,
    pub monotonic_ns: Option<Nanoseconds>,
    pub uncertainty_ns: Option<Nanoseconds>,
    pub counter: Option<RefreshCounter>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct RefreshCounter {
    pub epoch: u64,
    pub sequence: u64,
}
