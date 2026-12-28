use crate::LatestSource;

/// What a progress ring shows.
pub enum RingShare {
    /// The share a stream hands the ring, which the ring glides to. While the stream holds
    /// none, as before it names the key or after a failed read, the arc turns when
    /// `turns_without_share`, and the ring is empty otherwise.
    Followed { source: LatestSource<f64>, turns_without_share: bool },
    /// The share the ring's owner gives it, which shows at once.
    Fixed(f64),
    /// No share: the arc turns.
    Turning,
}
