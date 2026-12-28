//! 0.5.11: the grammar's `agrees`, `asides`, `declines` and `asks`: no
//! word in two of them, none already in `negation`, and gratitude is not
//! consent.

use super::{DE, EN};

#[test]
fn agreeing_declining_and_asking_words_never_overlap() -> Result<(), Box<dyn std::error::Error>> {
    for g in [&EN, &DE] {
        let classes = [g.agrees, g.asides, g.declines, g.asks, g.negation];
        for (i, a) in classes.iter().enumerate() {
            for b in classes.iter().skip(i + 1) {
                for word in *a {
                    assert!(!b.contains(word), "{word} in two classes");
                }
            }
        }
        for thanks in ["thanks", "thank", "danke"] {
            assert!(
                !g.agrees.contains(&thanks) && !g.asides.contains(&thanks),
                "{thanks} is not consent"
            );
        }
    }
    Ok(())
}
