// Progress backup: export the learning progress to a self-describing JSON
// file and import (merge) such a file back, e.g. to move progress between
// devices or to keep a copy before clearing it.
//
// File format (format 1):
//   { "app": "WortMeister", "format": 1, "app_version": "...",
//     "exported_at": "YYYY-MM-DD", "progress": <ProgressFile> }
// A plain progress.json (a bare ProgressFile) is accepted on import too.
//
// Import never throws existing progress away: it MERGES the file into the
// current progress (see `merge`).

use std::collections::HashMap;

use serde_json::{json, Value};

use crate::model::{CardProgress, ProgressFile};
use crate::util::today;

const APP_ID: &str = "WortMeister";
const FORMAT: u64 = 1;

/// Serialize progress into the backup file text (pretty JSON).
pub fn export_json(progress: &ProgressFile) -> Result<String, String> {
    let doc = json!({
        "app": APP_ID,
        "format": FORMAT,
        "app_version": env!("CARGO_PKG_VERSION"),
        "exported_at": today().to_string(),
        "progress": progress,
    });
    serde_json::to_string_pretty(&doc).map_err(|e| format!("export failed: {e}"))
}

/// Parse backup file text (or a bare progress.json) into a ProgressFile.
pub fn parse_import(text: &str) -> Result<ProgressFile, String> {
    let text = text.trim_start_matches('\u{feff}');
    let value: Value =
        serde_json::from_str(text).map_err(|e| format!("not a valid JSON file: {e}"))?;

    let inner = if let Some(p) = value.get("progress") {
        if value.get("app").and_then(Value::as_str) != Some(APP_ID) {
            return Err("this file was not created by WortMeister".into());
        }
        if value.get("format").and_then(Value::as_u64).unwrap_or(0) > FORMAT {
            return Err("this backup comes from a newer version of the app".into());
        }
        p.clone()
    } else if value.get("cards").is_some() {
        value
    } else {
        return Err("not a learning progress file".into());
    };

    serde_json::from_value(inner).map_err(|e| format!("bad progress data: {e}"))
}

/// Merge `incoming` into `local` and return the result.
/// - A card present on one side only is kept.
/// - For a card on both sides the more recently reviewed copy wins (ties go to
///   the copy with more answers).
/// - Daily review counts and new-word counts take the larger value per day.
pub fn merge(local: &ProgressFile, incoming: &ProgressFile) -> ProgressFile {
    let mut cards: HashMap<String, CardProgress> = local.cards.clone();
    for (id, inc) in &incoming.cards {
        let take = match cards.get(id) {
            Some(cur) => is_newer(inc, cur),
            None => true,
        };
        if take {
            cards.insert(id.clone(), inc.clone());
        }
    }
    ProgressFile {
        cards,
        daily_counts: max_per_key(&local.daily_counts, &incoming.daily_counts),
        new_counts: max_per_key(&local.new_counts, &incoming.new_counts),
    }
}

/// Whether card `a` is a later state than card `b`.
fn is_newer(a: &CardProgress, b: &CardProgress) -> bool {
    (a.last_review, a.correct + a.wrong) > (b.last_review, b.correct + b.wrong)
}

fn max_per_key(a: &HashMap<String, u32>, b: &HashMap<String, u32>) -> HashMap<String, u32> {
    let mut out = a.clone();
    for (k, v) in b {
        let e = out.entry(k.clone()).or_insert(0);
        *e = (*e).max(*v);
    }
    out
}
