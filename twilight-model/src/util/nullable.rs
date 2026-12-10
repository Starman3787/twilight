//! Deserialisation helper for fields that Discord may omit or send as `null`.

use serde::{Deserialize, Deserializer};

/// Deserialise an `Option<Option<T>>` so that `null` and absent differ.
///
/// Use with `#[serde(default)]`: an absent field is `None`, an explicit `null`
/// is `Some(None)` and a value is `Some(Some(value))`.
pub(crate) fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}
