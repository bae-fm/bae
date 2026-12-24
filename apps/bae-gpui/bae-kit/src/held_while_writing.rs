/// The value a view presents while writes of it are outstanding.
pub struct HeldWhileWriting<V> {
    value: V,
    writes: usize,
}

impl<V: PartialEq> HeldWhileWriting<V> {
    pub fn value(&self) -> &V {
        &self.value
    }

    pub fn show(held: &mut Option<Self>, value: V) -> bool {
        if held.as_ref().is_some_and(|held| held.value == value) {
            return false;
        }
        let writes = held.as_ref().map_or(0, |held| held.writes);
        *held = Some(Self { value, writes });
        true
    }

    pub fn start(held: &mut Option<Self>, value: V) -> bool {
        let changed = Self::show(held, value);
        if let Some(held) = held {
            held.writes += 1;
        }
        changed
    }

    pub fn end(held: &mut Option<Self>) -> bool {
        match held {
            Some(held) if held.writes > 1 => {
                held.writes -= 1;
                false
            }
            _ => held.take().is_some(),
        }
    }

    /// Ends one write's hold, and answers whether the view has to draw again: that was the last
    /// write, and `stored` isn't the value the view presented.
    pub fn release(held: &mut Option<Self>, stored: &V) -> bool {
        let presented_another = held.as_ref().is_some_and(|held| held.value != *stored);
        Self::end(held) && presented_another
    }
}
