use bae_gpui_bae_kit::BridgeError;

/// The answers a fixture supplies for each request, in delivery order.
#[derive(Clone)]
pub struct FakeAnswers<K, V>(Vec<(K, Vec<Result<V, BridgeError>>)>);

impl<K, V> Default for FakeAnswers<K, V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<K: PartialEq + std::fmt::Debug, V: Clone> FakeAnswers<K, V> {
    pub(super) fn entries_mut(&mut self) -> &mut [(K, Vec<Result<V, BridgeError>>)] {
        &mut self.0
    }

    pub fn set(&mut self, key: K, answers: Vec<Result<V, BridgeError>>) {
        if let Some((_, previous)) = self.0.iter_mut().find(|(given, _)| given == &key) {
            *previous = answers;
        } else {
            self.0.push((key, answers));
        }
    }

    pub(super) fn get(
        &self,
        name: &str,
        key: &K,
    ) -> Result<Vec<Result<V, BridgeError>>, BridgeError> {
        self.0
            .iter()
            .find(|(given, _)| given == key)
            .map(|(_, answers)| answers.clone())
            .ok_or_else(|| {
                BridgeError::internal(format!("The test supplied no answer for {name}({key:?})"))
            })
    }

    /// The first answer supplied for `key`, for a call that takes one answer.
    pub(super) fn first(&self, name: &str, key: &K) -> Result<V, BridgeError> {
        self.get(name, key)?.into_iter().next().ok_or_else(|| {
            BridgeError::internal(format!("The test supplied an empty answer sequence for {name}"))
        })?
    }
}
