//! Bot's per-model adapters (`docs/design/bot-model-adapters.md`, Bot v3
//! §3.10: "There's no per-engine logic outside the engine adapters"): one
//! adapter per supported model, data only, never logic. A model with no
//! adapter gets the shared request unchanged.
//!
//! An adapter answers a small-model gap a control run proved: the gate's
//! recorded request held everything, a strong model's offline answer was
//! right, and this model's was wrong. It never routes: its examples are
//! read by the model with the shared ones, in the same form (a condition
//! in words and what to do, never a quoted reply), and the model still
//! chooses. Curated: one to two models per tier.

mod apple_on_device;

/// One model's adapter.
#[derive(Debug)]
pub struct ModelAdapter {
    /// The model's id in the `models` section.
    pub model_id: &'static str,
    /// Examples beside the shared instructions' own, each a condition in
    /// words and what to do.
    pub examples: &'static [&'static str],
}

/// Every model with an adapter.
pub const ADAPTERS: &[&ModelAdapter] = &[&apple_on_device::ADAPTER];

/// The adapter of the model `id`, if it has one.
#[must_use]
pub fn for_model(id: Option<&str>) -> Option<&'static ModelAdapter> {
    let id = id?;
    ADAPTERS.iter().copied().find(|a| a.model_id == id)
}

#[cfg(test)]
mod tests {
    use super::{ADAPTERS, for_model};

    /// One adapter per model id; an unknown model, or none, has none.
    #[test]
    fn each_model_has_at_most_one_adapter() {
        for (at, adapter) in ADAPTERS.iter().enumerate() {
            assert!(
                ADAPTERS
                    .iter()
                    .skip(at + 1)
                    .all(|other| other.model_id != adapter.model_id),
                "{}",
                adapter.model_id
            );
            assert!(!adapter.examples.is_empty(), "{}", adapter.model_id);
        }
        assert!(for_model(Some("apple-on-device")).is_some());
        assert!(for_model(Some("qwen3-1-7b-q8")).is_none());
        assert!(for_model(None).is_none());
    }

    /// An adapter's examples say a condition and what to do, in the
    /// shared examples' form: no quoted reply a model could copy, and no
    /// word of the shared instructions' removals.
    #[test]
    fn an_adapters_examples_quote_no_reply() {
        for adapter in ADAPTERS {
            for example in adapter.examples {
                assert!(example.contains('\u{2192}'), "{example}");
                let (_, then) = example.split_once('\u{2192}').unwrap_or_default();
                assert!(!then.contains('\u{201c}'), "{example}");
                for gone in ["can't yet", "own words"] {
                    assert!(!example.contains(gone), "{example}");
                }
            }
        }
    }
}
