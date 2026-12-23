// WebAssembly bindings for the WortMeister core.
//
// This exposes the shared Rust logic (CSV parsing, SM-2 scheduling, dictation
// checking) to JavaScript running in the browser PWA. We call the core modules
// directly (not the C FFI) and exchange data as JSON strings, which map
// cleanly to/from JS objects via JSON.parse / JSON.stringify.

use wasm_bindgen::prelude::*;

use wortmeister_core::backup;
use wortmeister_core::model::{ProgressFile, Word};

use wortmeister_core::session::{self, GradeSnapshot};
use wortmeister_core::srs::Grade;
use wortmeister_core::util::{norm, parse_words};

use serde_json::json;

/// Core version string.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Parse vocabulary CSV text. Returns a JSON array of Word objects, or throws
/// a JS error with the message on failure.
#[wasm_bindgen]
pub fn parse_words_json(csv: &str) -> Result<String, JsError> {
    let words = parse_words(csv).map_err(|e| JsError::new(&e))?;
    serde_json::to_string(&words).map_err(|e| JsError::new(&e.to_string()))
}

/// Distinct levels (prefixed with "all") for a JSON array of words.
#[wasm_bindgen]
pub fn levels_json(words_json: &str) -> Result<String, JsError> {
    let words: Vec<Word> = serde_json::from_str(words_json)
        .map_err(|e| JsError::new(&format!("bad words: {e}")))?;

    serde_json::to_string(&session::levels(&words))
        .map_err(|e| JsError::new(&e.to_string()))
}

/// Build today's review queue. Inputs are JSON strings; returns a JSON array of
/// word IDs. `progress_json` may be "" or "null" for a fresh start.
#[wasm_bindgen]
pub fn make_queue_json(
    words_json: &str,
    progress_json: &str,
    level: &str,
    lesson: &str,
    daily_limit: usize,
) -> Result<String, JsError> {
    let words: Vec<Word> = serde_json::from_str(words_json)
        .map_err(|e| JsError::new(&format!("bad words: {e}")))?;
    let progress = parse_progress(progress_json)?;
    let queue = session::make_queue(&words, &progress, level, lesson, daily_limit);

    serde_json::to_string(&queue).map_err(|e| JsError::new(&e.to_string()))
}

/// Apply a grade to a card. `grade` is "again"|"hard"|"good"|"easy". Returns
/// JSON `{ progress, snapshot }`: the updated ProgressFile for the caller to
/// persist (localStorage) and a snapshot to hand to `undo_grade_json` when the
/// user goes back and changes the grade.
#[wasm_bindgen]
pub fn grade_card_json(
    progress_json: &str,
    word_id: &str,
    grade: &str,
) -> Result<String, JsError> {
    let mut progress = parse_progress(progress_json)?;
    let g = parse_grade(grade)?;
    let snapshot = session::grade_card_snap(&mut progress, word_id, g);
    Ok(json!({ "progress": progress, "snapshot": snapshot }).to_string())
}

/// Take back a grade using the snapshot returned by `grade_card_json`. Returns
/// the restored ProgressFile as JSON.
#[wasm_bindgen]
pub fn undo_grade_json(progress_json: &str, snapshot_json: &str) -> Result<String, JsError> {
    let mut progress = parse_progress(progress_json)?;
    let snap: GradeSnapshot = serde_json::from_str(snapshot_json)
        .map_err(|e| JsError::new(&format!("bad snapshot: {e}")))?;
    session::undo_grade(&mut progress, &snap);
    serde_json::to_string(&progress).map_err(|e| JsError::new(&e.to_string()))
}

/// Lenient dictation check: true when the normalized forms match.
#[wasm_bindgen]
pub fn check_answer(expected: &str, actual: &str) -> bool {
    norm(expected) == norm(actual)
}

/// Home-screen badge: how many reviews are due and how many new words are left
/// to learn today. Returns JSON `{ "review": n, "learn": k, "total": m }`.
#[wasm_bindgen]
pub fn due_summary_json(
    words_json: &str,
    progress_json: &str,
    level: &str,
    lesson: &str,
    daily_limit: usize,
) -> Result<String, JsError> {
    let words: Vec<Word> = serde_json::from_str(words_json)
        .map_err(|e| JsError::new(&format!("bad words: {e}")))?;
    let progress = parse_progress(progress_json)?;
    let s = session::stats(&words, &progress, level, lesson, daily_limit);
    Ok(json!({ "review": s.due, "learn": s.learn_today, "total": s.total }).to_string())
}

/// Learning statistics as JSON (same figures as the desktop home dashboard).
/// Input: words JSON + progress JSON + level/lesson filter + daily limit.
#[wasm_bindgen]
pub fn stats_json(
    words_json: &str,
    progress_json: &str,
    level: &str,
    lesson: &str,
    daily_limit: usize,
) -> Result<String, JsError> {
    let words: Vec<Word> = serde_json::from_str(words_json)
        .map_err(|e| JsError::new(&format!("bad words: {e}")))?;
    let progress = parse_progress(progress_json)?;
    serde_json::to_string(&session::stats(&words, &progress, level, lesson, daily_limit))
        .map_err(|e| JsError::new(&e.to_string()))
}


/// Export progress as backup file text (JSON). `progress_json` may be ""/"null".
#[wasm_bindgen]
pub fn export_progress_json(progress_json: &str) -> Result<String, JsError> {
    let progress = parse_progress(progress_json)?;
    backup::export_json(&progress).map_err(|e| JsError::new(&e))
}

/// Import backup text and merge it into the current progress. Returns the
/// merged ProgressFile as JSON, or throws when the text is not a valid backup.
#[wasm_bindgen]
pub fn import_progress_json(progress_json: &str, text: &str) -> Result<String, JsError> {
    let local = parse_progress(progress_json)?;
    let incoming = backup::parse_import(text).map_err(|e| JsError::new(&e))?;
    let merged = backup::merge(&local, &incoming);
    serde_json::to_string(&merged).map_err(|e| JsError::new(&e.to_string()))
}


// --- helpers ---------------------------------------------------------------

/// Parse a ProgressFile from JSON, treating empty/null as a fresh file.
fn parse_progress(s: &str) -> Result<ProgressFile, JsError> {
    let trimmed = s.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(ProgressFile::default());
    }
    serde_json::from_str(trimmed).map_err(|e| JsError::new(&format!("bad progress: {e}")))
}

/// Map a grade string to the core Grade enum.
fn parse_grade(s: &str) -> Result<Grade, JsError> {
    match s {
        "again" => Ok(Grade::Again),
        "hard" => Ok(Grade::Hard),
        "good" => Ok(Grade::Good),
        "easy" => Ok(Grade::Easy),
        other => Err(JsError::new(&format!("unknown grade: {other}"))),
    }
}
