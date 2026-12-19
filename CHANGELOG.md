# Changelog

All notable changes to Deutsch Worttrainer are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Goethe-Zertifikat A2 word list: 787 new entries appended to
  `data/vocabulary.csv` (IDs `A2-0001`..`A2-0787`, level `A2`, 30 words per
  `Lektion`, tags `goethe-a2`, nouns also tagged `noun`). Words already present
  in the A1 list are skipped. German examples come from the official PDF
  (`data/goethe-zertifikat_a2_wortliste.pdf`); Chinese meanings and example
  translations were added manually, please report mistakes.
- A1 rows and IDs are unchanged, so existing A1 learning progress is kept.

### Fixed
- PWA did not show updated vocabulary after deployment: the service worker
  served `vocabulary.csv` cache-first under an unchanged cache name. The cache
  version is bumped to `wortmeister-v3` and `vocabulary.csv` is now fetched
  network-first (cached copy used only when offline).

### Known issues
- Some entries are missing because the PDF layout splits headwords across lines
  (for example separable-prefix entries such as `weg-`, `weiter-`, `mit-` and a
  few split compounds). About 17 entries have no example sentence.

### Changed
- Replaced the vocabulary with the official Goethe-Zertifikat A1 "Start
  Deutsch 1" word list (714 entries, IDs `A1-0001`..`A1-0714`). Chinese
  translations were added manually; please report mistakes. The previous list
  is kept as `data/vocabulary_old.csv`.
- Existing learning progress no longer matches the new IDs and starts fresh.

## [0.0.9] - 2026-10-04

### Fixed
- Dictation mode: pressing Enter after typing an answer now checks the answer
  again. The input field requests keyboard focus every frame so the user can
  type immediately, but this re-grabbed focus on the same frame the field would
  otherwise lose it on Enter, which suppressed the `lost_focus()` signal the
  Enter check relied on. Enter is now detected while the field has focus
  (`has_focus()`), which is unaffected by the re-focus and restores the
  automatic answer check.

## [0.0.8] - 2026-10-04


### Fixed
- Chinese text no longer renders as empty boxes on macOS (and Linux). Font
  loading previously only searched Windows font paths, so no CJK-capable font
  was loaded on other platforms. Font setup is now platform-aware and tries the
  common system CJK fonts for each OS (PingFang / STHeiti / Hiragino on macOS,
  Microsoft YaHei / SimHei / SimSun on Windows, Noto Sans CJK / WenQuanYi on
  Linux), using the first one found.

### Added
- Cross-platform builds: a `build_macos.sh` script that produces a universal
  (Intel + Apple Silicon) binary and a double-clickable `.app` bundle, plus
  GitHub Actions workflows to build macOS and Windows binaries in the cloud.

## [0.0.7] - 2026-10-01

### Added
- Text-to-speech pronunciation using the platform speech backend (Windows
  SAPI), fully offline. A "🔊 播放读音" button on the learning card and the
  dictation card plays the German word on demand.
- Auto-play option on both cards: dictation shows "出题时自动播放读音" and
  learning shows "显示单词时自动播放读音". When enabled, each new card speaks
  the German word once (not on every UI frame). The two modes share one
  preference toggle.
- If the speech backend fails to initialise, a notice is shown and the app
  keeps working without audio. For accurate German pronunciation a German
  speech voice must be installed in Windows.

### Changed
- Text-to-speech now selects an installed German voice at startup, so words
  are pronounced in German instead of the default system voice (often English).
  If no German voice is installed, a notice explains how to add one via Windows
  language settings and playback falls back to the default voice.
- Home dashboard statistics reworked into three mutually exclusive buckets,
  all scoped to the current level / lesson filter: 未学新词 (no record yet),
  今日待复习 (studied and due today), 已掌握 (studied, scheduled for a future
  date). The three now add up to the filtered vocabulary count. The previous
  "已学习" / "今日到期" figures used inconsistent scopes (whole library vs.
  filtered) and could overlap, so they did not sum to the total.

## [0.0.6] - 2026-10-01

### Added
- Learning mode: pressing Enter now reveals the meaning and example, the same
  as clicking the "显示释义与例句" button.

### Changed
- Dictation mode: the answer input field now automatically receives keyboard
  focus so the user can start typing immediately without clicking it first.

## [0.0.5] - 2026-10-01

### Added
- Dictation now tolerates ASCII transcriptions of German umlauts and eszett,
  so `ue/ae/oe/ss` are accepted for `ü/ä/ö/ß` (e.g. `Fuesse` matches `Füße`).
- Keyboard shortcuts 1 / 2 / 3 / 4 in the review card to grade Again / Hard /
  Good / Easy without using the mouse; button labels show the shortcut.
- Search box in the vocabulary browser that filters by German, Chinese or tag.
- Learning statistics on the home page: overall accuracy (correct / wrong /
  percentage) and a 7-day review-count bar chart.

## [0.0.4] - 2026-09-30

### Added
- "帮助" (Help) menu in the top bar with an "关于" (About) item.
- About window showing the application name, version and a short description.

## [0.0.3] - 2026-09-30

### Fixed
- Corrected the SM-2 spaced-repetition scheduling. A successful review now
  follows the standard intervals (1 day, then 6 days, then previous interval
  multiplied by the ease factor) instead of the previous incorrect 3-day step.

### Changed
- Extracted the interval calculation into a shared `next_interval()` helper so
  Hard / Good / Easy grades reuse one code path via a factor multiplier.
- Introduced named constants `EASE_MIN` and `EASE_MAX` for the ease bounds.

### Added
- Corruption protection for `progress.json`: if the file exists but cannot be
  parsed, it is backed up to a timestamped `.bak` file and a notice is shown,
  instead of silently discarding all learning history.

## [0.0.2] - 2026-09-30

### Changed
- Refactored the single monolithic `main.rs` into focused modules for
  readability and maintainability:
  - `model.rs` - data types (`Word`, `CardProgress`, `ProgressFile`)
  - `util.rs` - date, text normalization, paths and CSV loading helpers
  - `srs.rs` - spaced-repetition scheduling (`Grade`, `apply_grade`)
  - `app.rs` - application state and core logic
  - `ui.rs` - all egui rendering
  - `main.rs` - entry point and font/window setup
- Reformatted all code with proper indentation and documentation comments.

### Fixed
- Removed a `useless_conversion` clippy warning in the font setup code.
