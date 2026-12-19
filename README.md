# Deutsch Worttrainer (Rust / cross-platform)

A local, offline German vocabulary learning and dictation app (Goethe A1, A2
and B1 word lists). Runs on Windows, macOS and Linux.

## Included
- Daily review queue with configurable daily limit
- Learning cards: German, Chinese meaning, German example and example translation
- Dictation mode with immediate checking, typo-tolerant comparison and feedback
- Spaced repetition grades: Again / Hard / Good / Easy
- Progress dashboard and streak
- Filters by level and lesson
- CSV-based extensible vocabulary store
- JSON progress sidecar, so vocabulary and learner history remain separate
- UTF-8 German/Chinese support, with platform-aware CJK font loading so Chinese
  renders correctly on Windows, macOS and Linux

## Build on Windows
1. Install the stable Rust toolchain from rustup.rs.
2. Unzip this project.
3. Run `build_windows.bat`.
4. Start `dist\DeutschWorttrainer.exe`.

## Build on macOS
1. Install the stable Rust toolchain from rustup.rs.
2. Install Xcode command line tools: `xcode-select --install`.
3. Run `chmod +x build_macos.sh && ./build_macos.sh` (or
   `./build_macos.sh universal` for a universal Intel + Apple Silicon binary).
4. Launch `dist/macos/DeutschWorttrainer.app`.

Note: the universal binary runs on the latest macOS (Intel and Apple Silicon).
Older macOS 10.x support is best-effort; see `build_macos.sh` for the
`MACOSX_DEPLOYMENT_TARGET` setting.

## Build in the cloud (GitHub Actions)
If you do not have a Mac, push the project to GitHub. The workflows in
`.github/workflows/` build the Windows and macOS artifacts on GitHub-hosted
runners; download them from the Actions run. Both workflows also support manual
triggering (workflow_dispatch).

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
