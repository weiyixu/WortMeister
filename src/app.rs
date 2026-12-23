// Application state and core (non-UI) logic: loading, saving, filtering,
// building the daily review queue and grading cards.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use rand::seq::SliceRandom;
use tts::{Tts, Voice};

use crate::model::{CardProgress, ProgressFile, Settings, Word};

use crate::backup;
use crate::srs::{apply_grade, Grade};
use crate::util::{
    app_dir, load_progress, load_settings, load_words, save_settings, today,
};


/// How many cards later a card graded Again is shown again in the session.
const REQUEUE_GAP: usize = 5;

/// The four screens the app can display.
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Home,
    Learn,
    Dictation,
    Browse,
}

/// What one grade changed, so it can be taken back when the user goes back to
/// that card and picks another familiarity level.
pub struct GradeUndo {
    id: String,
    /// The card's state before the grade; None when it was a new word.
    prev: Option<CardProgress>,
    /// Date the counters were incremented on.
    date: String,
}

/// Central application state, also implements eframe::App in the ui module.
pub struct App {
    pub words: Vec<Word>,
    pub progress: ProgressFile,
    pub progress_path: PathBuf,
    /// Path to the INI settings file, persisted next to the executable.
    pub settings_path: PathBuf,
    pub mode: Mode,

    pub level: String,
    pub lesson: String,
    pub daily_limit: usize,
    pub queue: Vec<usize>,
    pub pos: usize,
    pub revealed: bool,
    pub input: String,
    pub feedback: Option<bool>,
    pub notice: String,
    pub show_about: bool,
    pub search: String,
    /// Text-to-speech engine, None if the platform backend failed to init.
    pub tts: Option<Tts>,
    /// When true, dictation cards auto-play the German word on each new card.
    pub speak_on_dictation: bool,
    /// Queue position last auto-spoken, to avoid replaying every UI frame.
    pub spoken_pos: Option<usize>,
    /// Grades made in the current round, by queue position, for "上一个".
    pub undo: HashMap<usize, GradeUndo>,
    /// Whether the "clear progress" confirmation window is open.
    pub confirm_reset: bool,
}

impl App {
    pub fn new() -> Self {
        let base = app_dir();
        let progress_path = base.join("progress.json");
        let (progress, progress_notice) = load_progress(&progress_path);

        // Load persisted user settings (daily limit, etc.) from settings.ini.
        // A missing file yields defaults, so first run behaves as before.
        let settings_path = base.join("settings.ini");
        let settings = load_settings(&settings_path);


        let (words, words_notice) = match load_words(&base) {
            Ok(words) => (words, String::new()),
            Err(e) => (Vec::new(), e),
        };

        // Try to initialise the platform text-to-speech backend. On failure we
        // keep running without audio and surface a hint via the notice line.
        // When it succeeds, try to select a German voice so words are read with
        // correct German pronunciation instead of the default (often English).
        let (tts, tts_notice) = match Tts::default() {
            Ok(mut engine) => {
                let notice = select_german_voice(&mut engine);
                (Some(engine), notice)
            }
            Err(e) => (
                None,
                format!("语音功能不可用（{e}）。朗读按钮将不起作用。"),
            ),
        };

        // Combine any notices from loading progress and vocabulary.
        let notice = [progress_notice, words_notice, tts_notice]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        Self {
            words,
            progress,
            progress_path,
            settings_path,
            mode: Mode::Home,
            level: "全部".into(),
            lesson: "全部".into(),
            daily_limit: settings.daily_limit,
            queue: Vec::new(),
            pos: 0,
            revealed: false,
            input: String::new(),
            feedback: None,
            notice,
            show_about: false,
            search: String::new(),
            tts,
            speak_on_dictation: settings.speak_on_dictation,
            spoken_pos: None,
            undo: HashMap::new(),
            confirm_reset: false,
        }
    }

    /// Snapshot the current user-configurable state into a Settings value.
    fn current_settings(&self) -> Settings {
        Settings {
            daily_limit: self.daily_limit,
            speak_on_dictation: self.speak_on_dictation,
        }
    }

    /// Persist current settings to settings.ini, surfacing any error on the
    /// notice line. Called whenever a setting changes in the UI.
    pub fn save_settings(&mut self) {
        let settings = self.current_settings();
        if let Err(e) = save_settings(&self.settings_path, &settings) {
            self.notice = e;
        }
    }


    /// Speak the given text through the platform TTS backend, if available.
    /// Errors are surfaced on the notice line but never panic. Calling this
    /// again while speech is playing interrupts the previous utterance.
    pub fn speak(&mut self, text: &str) {
        if let Some(tts) = self.tts.as_mut() {
            // `interrupt = true` so rapid clicks cancel the prior word.
            if let Err(e) = tts.speak(text, true) {
                self.notice = format!("朗读失败: {e}");
            }
        }
    }

    /// Persist progress to disk, recording a notice on failure.
    pub fn save(&mut self) {
        match serde_json::to_string_pretty(&self.progress) {
            Ok(s) => {
                if let Err(e) = fs::write(&self.progress_path, s) {
                    self.notice = format!("保存失败: {e}");
                }
            }
            Err(e) => self.notice = format!("保存失败: {e}"),
        }
    }

    /// Whether word `i` matches the current level/lesson filters.
    pub fn filtered(&self, i: usize) -> bool {
        let w = &self.words[i];
        (self.level == "全部" || w.level == self.level)
            && (self.lesson == "全部" || w.lesson == self.lesson)
    }

    /// Number of new words still to learn today: the daily limit minus the
    /// words first learned today. Stays 0 once today's quota is done, so extra
    /// study afterwards does not change it.
    pub fn new_quota_left(&self) -> usize {
        let learned = self
            .progress
            .new_counts
            .get(&today().to_string())
            .copied()
            .unwrap_or(0) as usize;
        self.daily_limit.saturating_sub(learned)
    }

    /// Build the review queue for the given mode: every due review card plus
    /// the new words still left in today's quota. When the quota is already
    /// used up, a fresh batch of `daily_limit` new words is offered as extra
    /// study (the quota display is not changed by it).
    pub fn make_queue(&mut self, mode: Mode) {
        let t = today();
        let mut reviews: Vec<usize> = Vec::new();
        let mut fresh: Vec<usize> = Vec::new();
        for i in 0..self.words.len() {
            if !self.filtered(i) {
                continue;
            }
            match self.progress.cards.get(&self.words[i].id) {
                None => fresh.push(i),
                Some(p) if p.due <= t => reviews.push(i),
                Some(_) => {}
            }
        }

        let left = self.new_quota_left();
        let n_new = if left > 0 { left } else { self.daily_limit };
        let mut rng = rand::thread_rng();
        fresh.shuffle(&mut rng);
        fresh.truncate(n_new);

        let mut due = reviews;
        due.extend(fresh);
        due.shuffle(&mut rng);

        self.queue = due;
        self.undo.clear();
        self.pos = 0;
        self.spoken_pos = None;
        self.mode = mode;
        self.revealed = false;
        self.input.clear();
        self.feedback = None;
        self.notice = if self.queue.is_empty() {
            "今天没有到期词条。可以扩大筛选范围，或明天再复习。".into()
        } else {
            String::new()
        };
    }

    /// Grade the current card, advance the queue and persist progress.
    pub fn grade(&mut self, g: Grade) {
        if self.pos >= self.queue.len() {
            return;
        }

        let id = self.words[self.queue[self.pos]].id.clone();
        let date = today().to_string();
        let prev = self.progress.cards.get(&id).cloned();
        // A card without a record is being learned for the first time today.
        if prev.is_none() {
            *self.progress.new_counts.entry(date.clone()).or_insert(0) += 1;
        }
        let p = self
            .progress
            .cards
            .entry(id.clone())
            .or_insert_with(CardProgress::new);
        apply_grade(p, g);

        *self.progress.daily_counts.entry(date.clone()).or_insert(0) += 1;
        self.undo.insert(self.pos, GradeUndo { id, prev, date });

        self.save();
        // A lapsed card comes back later in this session until it is
        // answered correctly.
        if matches!(g, Grade::Again) {
            let cur = self.queue[self.pos];
            let at = (self.pos + 1 + REQUEUE_GAP).min(self.queue.len());
            self.queue.insert(at, cur);
        }
        self.pos += 1;
        self.reset_card_state();
    }

    /// Clear the per-card UI state when the current card changes.
    fn reset_card_state(&mut self) {
        self.revealed = false;
        self.input.clear();
        self.feedback = None;
        self.spoken_pos = None;
    }

    /// Go back to the previous card. If it was graded in this round, that
    /// grade is taken back so a different familiarity level can be chosen.
    pub fn go_prev(&mut self) {
        if self.pos == 0 {
            return;
        }
        self.pos -= 1;
        if let Some(u) = self.undo.remove(&self.pos) {
            // Drop the re-queued copy added when this card was graded Again.
            let cur = self.queue[self.pos];
            if let Some(off) = self.queue[self.pos + 1..].iter().position(|&q| q == cur) {
                self.queue.remove(self.pos + 1 + off);
            }
            match u.prev {
                Some(p) => {
                    self.progress.cards.insert(u.id.clone(), p);
                }
                None => {
                    self.progress.cards.remove(&u.id);
                    if let Some(n) = self.progress.new_counts.get_mut(&u.date) {
                        *n = n.saturating_sub(1);
                    }
                }
            }
            if let Some(n) = self.progress.daily_counts.get_mut(&u.date) {
                *n = n.saturating_sub(1);
            }
            self.save();
        }
        self.reset_card_state();
    }

    /// Skip to the next card without grading the current one.
    pub fn go_next(&mut self) {
        if self.pos < self.queue.len() {
            self.pos += 1;
            self.reset_card_state();
        }
    }

    /// Save the learning progress to a backup file chosen by the user.
    pub fn export_progress(&mut self) {
        let name = format!("wortmeister-progress-{}.json", today());
        let Some(path) = rfd::FileDialog::new()
            .set_title("保存学习进度")
            .set_file_name(name)
            .add_filter("学习进度 (JSON)", &["json"])
            .save_file()
        else {
            return; // cancelled
        };
        let result = backup::export_json(&self.progress)
            .and_then(|text| fs::write(&path, text).map_err(|e| e.to_string()));
        self.notice = match result {
            Ok(()) => format!("学习进度已保存到 {}", path.display()),
            Err(e) => format!("保存学习进度失败: {e}"),
        };
    }

    /// Import a backup file chosen by the user and merge it into the current
    /// progress (newer card state wins, nothing is deleted).
    pub fn import_progress(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("导入学习进度")
            .add_filter("学习进度 (JSON)", &["json"])
            .pick_file()
        else {
            return; // cancelled
        };
        let result = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| backup::parse_import(&text));
        match result {
            Ok(incoming) => {
                let before = self.progress.cards.len();
                self.progress = backup::merge(&self.progress, &incoming);
                let added = self.progress.cards.len() - before;
                self.queue.clear();
                self.undo.clear();
                self.pos = 0;
                self.save();
                self.notice = format!(
                    "已导入学习进度：文件中共 {} 个词，新增 {} 个词，当前共 {} 个词。",
                    incoming.cards.len(),
                    added,
                    self.progress.cards.len()
                );
            }
            Err(e) => self.notice = format!("导入学习进度失败: {e}"),
        }
    }

    /// Delete all learning progress (cards, daily counts) and save.
    pub fn reset_progress(&mut self) {
        self.progress = ProgressFile::default();
        self.undo.clear();
        self.queue.clear();
        self.pos = 0;
        self.save();
    }

    /// Distinct levels present in the vocabulary, prefixed with "全部".
    pub fn levels(&self) -> Vec<String> {
        let mut v: Vec<_> = self.words.iter().map(|w| w.level.clone()).collect();
        v.sort();
        v.dedup();
        v.insert(0, "全部".into());
        v
    }

    /// Distinct lessons for the current level, prefixed with "全部".
    pub fn lessons(&self) -> Vec<String> {
        let mut v: Vec<_> = self
            .words
            .iter()
            .filter(|w| self.level == "全部" || w.level == self.level)
            .map(|w| w.lesson.clone())
            .collect();
        v.sort();
        v.dedup();
        v.insert(0, "全部".into());
        v
    }
}

/// Whether a voice speaks German, based on its BCP-47 language tag (de, de-DE,
/// de-AT, ...). The tag is compared case-insensitively against the "de" prefix.
fn is_german(voice: &Voice) -> bool {
    let lang = voice.language().to_string().to_lowercase();
    lang == "de" || lang.starts_with("de-")
}

/// Select a German voice on the engine if one is installed. Returns an empty
/// string on success, or a user-facing notice when no German voice is found
/// (or the voice list cannot be read), so callers can surface a hint.
fn select_german_voice(engine: &mut Tts) -> String {
    let voices = match engine.voices() {
        Ok(v) => v,
        // Some backends do not support enumerating voices; leave the default.
        Err(_) => return String::new(),
    };

    if let Some(de) = voices.iter().find(|v| is_german(v)) {
        if let Err(e) = engine.set_voice(de) {
            return format!("无法设置德语语音（{e}），将使用默认语音。");
        }
        return String::new();
    }

    "未检测到德语语音，朗读可能使用其他语言发音。请在 Windows 设置中添加德语语音包\
     （设置 → 时间和语言 → 语言和区域 → 添加语言 → Deutsch，并安装语音功能）。"
        .into()
}


