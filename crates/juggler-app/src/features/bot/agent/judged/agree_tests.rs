//! 0.5.11: the grammar's `agrees`, `asides`, `declines` and `asks`: no
//! word in two of them, none already in `negation`, and gratitude is not
//! consent.

use super::{DE, EN};

#[test]
fn agreeing_declining_and_asking_words_never_overlap() -> Result<(), Box<dyn std::error::Error>> {
    for g in [&EN, &DE] {
        let classes = [g.agrees, g.asides, g.declines, g.asks, g.negation, g.thanks];
        for (i, a) in classes.iter().enumerate() {
            for b in classes.iter().skip(i + 1) {
                for word in *a {
                    assert!(!b.contains(word), "{word} in two classes");
                }
            }
        }
        for clear in g.affirms {
            assert!(g.agrees.contains(clear), "{clear}: a clear yes is a yes");
        }
        for pair in g.dismissals {
            assert_eq!(pair.split(' ').count(), 2, "{pair}: read as a pair");
        }
        for weak in ["ok", "okay", "fine"] {
            assert!(!g.affirms.contains(&weak), "{weak} is not a clear yes");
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
