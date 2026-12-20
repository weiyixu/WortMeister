// UI-agnostic learning session logic: build the due-card queue from words +
// progress, and apply a grade to a card. The desktop app's App struct and the
// iOS SwiftUI view both drive these same functions, so scheduling behaviour is
// identical across platforms.

use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

use crate::model::{CardProgress, ProgressFile, Word};
use crate::srs::{apply_grade, Grade};
use crate::util::today;


/// Whether word `w` matches the given level/lesson filters.
/// The sentinel value "all" (any case) means "no filter on this field".
fn filtered(w: &Word, level: &str, lesson: &str) -> bool {
    let level_ok = level.eq_ignore_ascii_case("all") || w.level == level;
    let lesson_ok = lesson.eq_ignore_ascii_case("all") || w.lesson == lesson;
    level_ok && lesson_ok
}

/// New words still to learn today: `daily_limit` minus the words first learned
/// today (never below 0). Once today's quota is used up it stays 0, so extra
/// study afterwards does not change it.
pub fn new_quota_left(progress: &ProgressFile, daily_limit: usize) -> usize {
    let learned = progress
        .new_counts
        .get(&today().to_string())
        .copied()
        .unwrap_or(0) as usize;
    daily_limit.saturating_sub(learned)
}

/// Build a session queue: every due review card plus new (never studied) words.
/// `daily_limit` is the number of NEW words per day. New words fill the quota
/// still left today; when the quota is already used up, a fresh batch of
/// `daily_limit` new words is offered as extra study. Shuffled; returns word IDs.
pub fn make_queue(
    words: &[Word],
    progress: &ProgressFile,
    level: &str,
    lesson: &str,
    daily_limit: usize,
) -> Vec<String> {
    let t = today();
    let mut reviews: Vec<String> = Vec::new();
    let mut fresh: Vec<String> = Vec::new();
    for w in words.iter().filter(|w| filtered(w, level, lesson)) {
        match progress.cards.get(&w.id) {
            None => fresh.push(w.id.clone()),
            Some(p) if p.due <= t => reviews.push(w.id.clone()),
            Some(_) => {}
        }
    }

    let left = new_quota_left(progress, daily_limit);
    let n_new = if left > 0 { left } else { daily_limit };
    let mut rng = rand::thread_rng();
    fresh.shuffle(&mut rng);
    fresh.truncate(n_new);

    let mut queue = reviews;
    queue.extend(fresh);
    queue.shuffle(&mut rng);
    queue
}

/// What a grade changed, so it can be taken back when the user goes back and
/// picks another familiarity level for the same card.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GradeSnapshot {
    pub word_id: String,
    /// The card's state before the grade; None when it was a new word.
    pub prev: Option<CardProgress>,
    /// Date (YYYY-MM-DD) the counters were incremented on.
    pub date: String,
}

/// Apply a grade to the card with `word_id`, mutating `progress` in place and
/// incrementing today's counters. Returns a snapshot for `undo_grade`.
pub fn grade_card_snap(progress: &mut ProgressFile, word_id: &str, g: Grade) -> GradeSnapshot {
    let date = today().to_string();
    let prev = progress.cards.get(word_id).cloned();
    // A card without a record is being learned for the first time today.
    if prev.is_none() {
        *progress.new_counts.entry(date.clone()).or_insert(0) += 1;
    }
    let p = progress
        .cards
        .entry(word_id.to_string())
        .or_insert_with(CardProgress::new);
    apply_grade(p, g);

    *progress.daily_counts.entry(date.clone()).or_insert(0) += 1;

    GradeSnapshot {
        word_id: word_id.to_string(),
        prev,
        date,
    }
}

/// Apply a grade (see `grade_card_snap`), discarding the snapshot.
pub fn grade_card(progress: &mut ProgressFile, word_id: &str, g: Grade) {
    let _ = grade_card_snap(progress, word_id, g);
}

/// Take back a grade made by `grade_card_snap`: restore the card and roll the
/// counters back.
pub fn undo_grade(progress: &mut ProgressFile, snap: &GradeSnapshot) {
    match &snap.prev {
        Some(p) => {
            progress.cards.insert(snap.word_id.clone(), p.clone());
        }
        None => {
            progress.cards.remove(&snap.word_id);
            if let Some(n) = progress.new_counts.get_mut(&snap.date) {
                *n = n.saturating_sub(1);
            }
        }
    }
    if let Some(n) = progress.daily_counts.get_mut(&snap.date) {
        *n = n.saturating_sub(1);
    }
}

/// Distinct levels present in the vocabulary, sorted, prefixed with "all".
pub fn levels(words: &[Word]) -> Vec<String> {
    let mut v: Vec<String> = words.iter().map(|w| w.level.clone()).collect();
    v.sort();
    v.dedup();
    v.insert(0, "all".into());
    v
}

/// Reviews done on one day, for the 7-day chart.
#[derive(Serialize)]
pub struct DayCount {
    /// "MM-DD".
    pub date: String,
    pub count: u32,
}

/// Learning statistics, mirroring the desktop home dashboard. Serialized to
/// JSON for the PWA statistics screen.
#[derive(Serialize)]
pub struct Stats {
    /// Words inside the level / lesson filter (= new + due + mastered).
    pub total: usize,
    /// No learning record yet.
    pub new: usize,
    /// Studied, and the review date has arrived (today or earlier).
    pub due: usize,
    /// Studied, but scheduled for a future date.
    pub mastered: usize,
    /// New words still to learn today (daily limit minus words first learned
    /// today, never more than the unlearned words left).
    pub learn_today: usize,
    /// Number of reviews done today.
    pub reviews_today: u32,
    /// Sum of all correct answers across cards.
    pub total_correct: u32,
    /// Sum of all wrong answers across cards.
    pub total_wrong: u32,
    /// Overall accuracy percentage (0-100), 0 when no answers yet.
    pub accuracy: u32,
    /// Review counts for the last 7 days, oldest first (today last).
    pub last7: Vec<DayCount>,
}

/// Compute statistics for the words inside the level / lesson filter.
pub fn stats(
    words: &[Word],
    progress: &ProgressFile,
    level: &str,
    lesson: &str,
    daily_limit: usize,
) -> Stats {
    let t = today();

    let (mut new, mut due, mut mastered) = (0usize, 0usize, 0usize);
    for w in words.iter().filter(|w| filtered(w, level, lesson)) {
        match progress.cards.get(&w.id) {
            None => new += 1,
            Some(p) if p.due <= t => due += 1,
            Some(_) => mastered += 1,
        }
    }

    let (mut total_correct, mut total_wrong) = (0u32, 0u32);
    for p in progress.cards.values() {
        total_correct += p.correct;
        total_wrong += p.wrong;
    }
    let answered = total_correct + total_wrong;
    let accuracy = if answered > 0 {
        ((total_correct as f64 / answered as f64) * 100.0).round() as u32
    } else {
        0
    };

    let reviews_today = progress
        .daily_counts
        .get(&t.to_string())
        .copied()
        .unwrap_or(0);

    let last7 = (0..7)
        .rev()
        .map(|d| {
            let date = t - chrono::Duration::days(d);
            DayCount {
                date: date.format("%m-%d").to_string(),
                count: progress
                    .daily_counts
                    .get(&date.to_string())
                    .copied()
                    .unwrap_or(0),
            }
        })
        .collect();

    Stats {
        total: new + due + mastered,
        new,
        due,
        mastered,
        learn_today: new_quota_left(progress, daily_limit).min(new),
        reviews_today,
        total_correct,
        total_wrong,
        accuracy,
        last7,
    }
}


/// Distinct lessons for `level` (or all levels when "all"), prefixed "all".
pub fn lessons(words: &[Word], level: &str) -> Vec<String> {
    let mut v: Vec<String> = words
        .iter()
        .filter(|w| level.eq_ignore_ascii_case("all") || w.level == level)
        .map(|w| w.lesson.clone())
        .collect();
    v.sort();
    v.dedup();
    v.insert(0, "all".into());
    v
}
