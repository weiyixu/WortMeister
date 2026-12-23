# Changelog

All notable changes to Deutsch Worttrainer are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1] - 2026-12-24

### Removed
- The iOS (SwiftUI) and macOS versions: the `ios/` folder, `build_macos.sh`,
  `IOS_PLAN.md`, the `ios.yml` and `build-macos.yml` workflows, the C FFI in
  `core` (`ffi.rs`, `core/include/`) and the macOS/Linux font paths. The
  project now targets the web app (PWA) and the Windows desktop app only. The
  Release workflow builds just the Windows zip and the web zip. The removed
  code is still available in git history (up to v0.1.0).

### Added
- Web: a "显示单词时自动朗读" switch on the learn-mode review screen (same
  option the desktop app has). When on, each word is read aloud as its card
  is shown; the choice is remembered. Dictation mode still always plays the
  word, so the switch is hidden there. Cache version bumped to
  `wortmeister-v9`.

### Fixed
- Web: saving the level / daily limit no longer overwrites other saved
  settings (settings are now merged when saved).

## [0.1.0] - 2026-12-24

### Added
- Save and import learning progress on desktop, web and iOS. "保存学习进度"
  writes a self-describing backup file (`wortmeister-progress-<date>.json`);
  "导入学习进度" reads such a file (or a plain `progress.json`) back.
  - Desktop: system file dialogs (new `rfd` dependency) on the home screen.
  - Web: the system share sheet where available (e.g. iPhone), otherwise a
    normal download; import uses a file picker.
  - iOS: `fileExporter` / `fileImporter` in a new "Backup" section.
- Import MERGES into the current progress instead of overwriting it: a card
  on both sides keeps the more recently reviewed state, cards on one side
  only are kept, and the per-day review / new-word counts take the larger
  value. Files from other apps or from a newer backup format are rejected
  with a message and change nothing. This also makes it possible to move
  progress between devices.
- Core / FFI / WASM: `backup` module, `wm_export_progress`,
  `wm_import_progress`, `export_progress_json`, `import_progress_json`.

## [0.0.12] - 2026-12-23

### Changed
- Scheduling (desktop, web and iOS share the same rules): Hard now grows
  slower than Good (factor 0.8, never longer than Good); the first Easy
  review is at least 3 days; Again keeps 30% of the previous interval for the
  next successful review instead of restarting from 1 / 6 days.
- A card graded Again is shown again 5 cards later in the same session until
  it is answered correctly; going back ("上一个") removes that extra copy.

### Added
- Optional `lapse_interval` field in card progress (old progress files load
  unchanged).

## [0.0.11] - 2026-12-20

### Added
- Review screen: "上一个" / "下一个" buttons on desktop, web and iOS. Going
  back to a card you already graded takes that grade back (the card, the
  review count and the new-word count are restored), so you can pick another
  familiarity level; "下一个" skips a card without grading it.
- "清除背诵记录" (clear learning progress) button on the desktop home screen
  and in the iOS app, same as the web version (asks for confirmation).
- Web statistics screen now shows the same figures as the desktop home
  dashboard (筛选范围 / 未学新词 / 今日待复习 / 已掌握 / 今日需学习, accuracy
  and the 7-day review chart) and follows the level and daily-limit settings.
- Core / FFI: `wm_grade_card_snap` and `wm_undo_grade` (iOS), and
  `undo_grade_json` (web), used by "上一个".
- Review screen: Space now also reveals the meaning and examples (in
  addition to Enter) on desktop, web and iOS. The web and iOS versions also
  support the 1-4 keys for grading.

### Changed
- "每日数量" is now the number of NEW words per day. A session contains every
  due review card plus the new words still left in today's quota. If today's
  quota is already used up, starting again offers a fresh batch of
  `daily_limit` new words as extra study.
- Home dashboard / statistics: new "今日需学习" figure after "已掌握" =
  new words still to learn today (daily limit minus words first learned
  today). It follows the daily limit and today's progress, and stays at 0 once
  the quota is done (extra study does not change it). "今日待复习" now counts
  only studied cards that are due. Web: home badge shows
  "今日需学习 N 词 · 待复习 M 词" and follows the daily-limit slider.
- `progress.json` gets a `new_counts` map (date -> words first learned that
  day); old files without it load fine.
- `build_macos.sh` now takes the app version from `Cargo.toml`.

## [0.0.10] - 2026-12-19

### Added
- Goethe-Zertifikat A2 word list: 787 new entries appended to
  `data/vocabulary.csv` (IDs `A2-0001`..`A2-0787`, level `A2`, 30 words per
  `Lektion`, tags `goethe-a2`, nouns also tagged `noun`). Words already present
  in the A1 list are skipped. German examples come from the official PDF
  (`data/goethe-zertifikat_a2_wortliste.pdf`); Chinese meanings and example
  translations were added manually, please report mistakes.
- Goethe-Zertifikat B1 word list: 2095 new entries appended to
  `data/vocabulary.csv` (IDs `B1-0001`..`B1-2095`, level `B1`, 30 words per
  `Lektion`, tags `goethe-b1`, nouns also tagged `noun`). Words already
  present in the A1/A2 lists are skipped. German examples come from the
  official PDF (`data/Goethe-Zertifikat_B1_Wortliste.pdf`); Chinese meanings
  and example translations were added manually, please report mistakes.
  `B1-0001`..`B1-1812` come from the alphabetical list; `B1-1813`..`B1-2095`
  were added in a second pass from the word-group part of the PDF
  (abbreviations, anglicisms, school, politics, animals, time words, ...) and
  from entries the first pass dropped by mistake (reflexive verbs such as
  `sich anziehen`, nouns without article such as `Abitur`, word stems such as
  `eigen`, `einzig`).
- `data/ext_report.md` and `data/ours_not_ext_report.md`: comparison of the word
  list with the public `deutsch-karten` list (github.com/hasharmujahid/
  deutsch-karten). It is frequency-based, not the official Goethe levels.
- 820 frequency-list words that the official lists do not contain were added
  after comparing with that list (A1 `A1-0715`..`A1-0751`, A2 `A2-0788`..
  `A2-0896`, B1 `B1-2096`..`B1-2769`). Only the headword was taken from it; the
  Chinese meanings were written by hand and there are no example sentences.
  They carry the tag `freq-list` so they can be told apart from the official
  rows (filter by tag, or set `enabled` to `false`).
- 2506 more frequency-list words for levels B2 (`B2-0001`..`B2-1833`), C1
  (`C1-0001`..`C1-0354`) and C2 (`C2-0001`..`C2-0319`), same rules as above:
  headword only, Chinese meanings written by hand, no examples, tag
  `freq-list`. These levels have no official Goethe word list in this project,
  and the level assignment comes from the frequency list, so it is approximate.
  Part of the source list is licensed CC BY-NC 4.0 (only headwords were used).
- A1 and A2 rows and IDs are unchanged, so existing learning progress is kept.
- New app icon (German flag with a white "W"), master file
  `assets/Designer.png`. `python assets/make_icons.py` (requires Pillow)
  generates `assets/icon.ico`, `assets/icon_rgba.bin` and the PWA icons in
  `web/public/icons/`.
- Desktop app icon: the window/taskbar icon is set from
  `assets/icon_rgba.bin`, and `build.rs` (via `winres`) embeds
  `assets/icon.ico` into the Windows exe.

### Fixed
- PWA did not show updated vocabulary after deployment: the service worker
  served `vocabulary.csv` cache-first under an unchanged cache name. The cache
  version is bumped to `wortmeister-v3` and `vocabulary.csv` is now fetched
  network-first (cached copy used only when offline).
- PWA: the "朗读" (speak) button is no longer shown on the "本轮完成" screen,
  where there is no word to read. It is replaced by a "确定" button that
  returns to the home screen. Cache version bumped to `wortmeister-v5` so the
  updated `main.js` and icons are picked up.

### Changed
- Cleaned the German headwords of 262 existing entries: plural markers such as
  `, -e`, `, -ü, e`, `, Daten` and cut-off region tags such as `(D` are removed
  (`der Zug, -ü, e` -> `der Zug`). IDs and all other columns are unchanged, so
  learning progress is kept.
- Replaced the vocabulary with the official Goethe-Zertifikat A1 "Start
  Deutsch 1" word list (714 entries, IDs `A1-0001`..`A1-0714`). Chinese
  translations were added manually; please report mistakes. The previous list
  is kept as `data/vocabulary_old.csv`.
- Existing learning progress no longer matches the new IDs and starts fresh.

### Known issues
- About 17 A2 entries and 404 B1 entries have no example sentence, because the
  example in the PDF was cut off by the page layout or did not belong to the
  headword. Chinese meanings and translations were written by hand and may
  contain mistakes.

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
