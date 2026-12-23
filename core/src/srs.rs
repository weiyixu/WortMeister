// Spaced-repetition scheduling based on the SM-2 algorithm. Applies a review
// grade to a CardProgress and computes the next interval and due date.
//
// SM-2 reference intervals for a successful review:
//   repetition 1 -> 1 day (Easy: at least 3 days; after a lapse: the reduced
//                          interval remembered in `lapse_interval`)
//   repetition 2 -> 6 days
//   repetition n -> round(previous_interval * ease)
// The ease factor is bounded to a sane range [1.3, 3.2].

use chrono::Duration;
use serde::{Deserialize, Serialize};

use crate::model::CardProgress;
use crate::util::today;

/// Lower and upper bounds for the ease factor.
const EASE_MIN: f32 = 1.3;
const EASE_MAX: f32 = 3.2;
/// Interval multiplier for Hard / Easy (Good is 1.0).
const HARD_FACTOR: f32 = 0.8;
const EASY_FACTOR: f32 = 1.3;
/// Minimum first interval (days) when a new card is graded Easy.
const EASY_FIRST_DAYS: i64 = 3;
/// Fraction of the previous interval kept after a lapse (Again).
const LAPSE_KEEP: f32 = 0.3;

/// The four review grades presented after a card is revealed.
/// Serialize/Deserialize so a grade can be passed across the WASM boundary.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Grade {
    Again,
    Hard,
    Good,
    Easy,
}

/// Update a card's scheduling state for the given grade.
pub fn apply_grade(p: &mut CardProgress, g: Grade) {
    match g {
        // Lapse: restart the streak and review again tomorrow, but remember a
        // reduced version of the old interval for the next successful review.
        Grade::Again => {
            let keep = (p.interval_days as f32 * LAPSE_KEEP).round() as i64;
            p.repetitions = 0;
            p.lapse_interval = keep.max(1);
            p.interval_days = 1;
            p.ease = (p.ease - 0.2).max(EASE_MIN);
            p.wrong += 1;
        }
        // Recalled with difficulty: slower growth than Good, ease reduced.
        Grade::Hard => {
            p.repetitions += 1;
            let good = next_interval(p, 1.0);
            p.ease = (p.ease - 0.15).max(EASE_MIN);
            let hard = next_interval(p, HARD_FACTOR);
            // Hard must never schedule later than Good.
            p.interval_days = hard.min(good);
            p.correct += 1;
        }
        // Recalled correctly: standard SM-2 growth.
        Grade::Good => {
            p.repetitions += 1;
            p.interval_days = next_interval(p, 1.0);
            p.correct += 1;
        }
        // Recalled easily: increase ease and grow faster.
        Grade::Easy => {
            p.repetitions += 1;
            p.ease = (p.ease + 0.15).min(EASE_MAX);
            let easy = next_interval(p, EASY_FACTOR);
            // First success: jump straight to a few days.
            p.interval_days = if p.repetitions == 1 {
                easy.max(EASY_FIRST_DAYS)
            } else {
                easy
            };
            p.correct += 1;
        }
    }

    if !matches!(g, Grade::Again) {
        p.lapse_interval = 0;
    }
    p.last_review = Some(today());
    p.due = today() + Duration::days(p.interval_days);
}

/// Compute the next interval for a successful review following SM-2, applying
/// an extra `factor` multiplier for the Hard/Easy variants.
///
/// Assumes `p.repetitions` has already been incremented for this review.
/// After a lapse (Again) `lapse_interval` holds the reduced interval, used as
/// the first-step base so progress is not thrown away entirely.
fn next_interval(p: &CardProgress, factor: f32) -> i64 {
    let prev = p.interval_days.max(1) as f32;
    let base = match p.repetitions {
        0 | 1 => p.lapse_interval.max(1) as f32,
        2 => 6.0,
        _ => prev * p.ease,
    };
    (base * factor).round().max(1.0) as i64
}
