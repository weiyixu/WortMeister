# Deutsch Worttrainer (Rust / cross-platform)

A local, offline German vocabulary learning and dictation app (Goethe A1, A2
and B1 word lists). Two versions share the same Rust logic:
- a **Windows** desktop app (egui), and
- a **web app** (PWA, Rust compiled to WebAssembly) that also runs on phones;
  see `web/README.md`.

## Included
- Daily review queue with configurable daily limit
- Learning cards: German, Chinese meaning, German example and example translation
- Dictation mode with immediate checking, typo-tolerant comparison and feedback
- Spaced repetition grades: Again / Hard / Good / Easy
- Progress dashboard and streak
- Filters by level and lesson
- CSV-based extensible vocabulary store
- JSON progress sidecar, so vocabulary and learner history remain separate
- UTF-8 German/Chinese support (CJK font loaded from the Windows system fonts)
- Save / import learning progress as a backup file (desktop and web); importing
  merges into the current progress instead of overwriting it

## Build on Windows
1. Install the stable Rust toolchain from rustup.rs.
2. Unzip this project.
3. Run `build_windows.bat`.
4. Start `dist\DeutschWorttrainer.exe`.

## Build in the cloud (GitHub Actions)
The workflows in `.github/workflows/` build the Windows exe and publish the web
app (GitHub Pages) on GitHub-hosted runners. Pushing a tag such as `v0.1.2`
runs `release.yml`, which attaches the Windows zip and the web zip to a GitHub
Release. All workflows also support manual triggering (workflow_dispatch).

## Runtime files
At first launch the program searches for `vocabulary.csv` beside the executable,
then `data\vocabulary.csv`. Progress is stored as `progress.json` beside the
executable.

## CSV schema
Required columns:
`id,level,lesson,german,chinese,example,example_zh,tags,enabled`

Rules:
- UTF-8 CSV with a header row.
- `id` must be unique and stable. Never reuse an old ID for another word.
- `level` examples: `A1.1`, `A1.2`, `A2.1`.
- `lesson` is free text and can follow your textbook structure.
- `tags` uses semicolons, for example `work;radar;technical`.
- `enabled` accepts `true` or `false`.
- Quote fields containing commas or quotation marks according to standard CSV rules.
- Add new rows without changing the program. Existing learning progress remains linked by `id`.

Example:
```csv
id,level,lesson,german,chinese,example,example_zh,tags,enabled
A2-0001,A2.1,Lektion 1,die Messung,测量,"Die Messung ist abgeschlossen.",测量已经完成。,work;technical,true
```

## Data note
The included vocabulary follows the official Goethe-Zertifikat word lists:
714 A1 entries (`A1-0001`..`A1-0714`, Start Deutsch 1), 787 A2 entries
(`A2-0001`..`A2-0787`, Goethe-Zertifikat A2) and 2,095 B1 entries
(`B1-0001`..`B1-2095`, Goethe-Zertifikat B1); words that already appear in a
lower level are not repeated. German example sentences come from the official
lists; Chinese meanings and example translations were added manually and can be
edited directly in the CSV.

On top of that, 820 frequent words that the official lists do not contain were
added to A1/A2/B1, plus 2,506 words for B2 (1,833), C1 (354) and C2 (319) (all
tagged `freq-list`, no example sentences; B2/C1/C2 levels are approximate, taken
from a frequency list). Use the level filter (`A1` .. `C2`) to switch lists and
the tag filter or the `enabled` column to hide the `freq-list` rows.
