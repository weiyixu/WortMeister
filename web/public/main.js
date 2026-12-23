// main.js - PWA glue code.
//
// Loads the WASM module (built from the shared Rust core), reads vocabulary.csv,
// drives the home + review UI, persists progress in localStorage and speaks
// German via the browser Web Speech API. All vocabulary/scheduling logic lives
// in Rust/WASM; this file is only presentation + storage + audio.

import init, {
  parse_words_json,
  levels_json,
  make_queue_json,
  grade_card_json,
  undo_grade_json,
  check_answer,
  due_summary_json,
  stats_json,
  export_progress_json,
  import_progress_json,
  version,
} from "./pkg/wortmeister_wasm.js";


const PROGRESS_KEY = "wortmeister.progress.v1";
const SETTINGS_KEY = "wortmeister.settings.v1";

const state = {
  words: [],          // array of Word objects
  wordsJson: "[]",    // cached JSON string for WASM calls
  byId: new Map(),    // id -> Word
  queue: [],          // array of word IDs
  pos: 0,
  mode: "learn",      // "learn" | "dictation"
  revealed: false,
  // Grades made in this round, by queue position, so "previous" can take a
  // grade back and let the user pick another familiarity level.
  snapshots: new Map(),
  // Dictation result for the current card, preserved across re-renders so the
  // "correct/wrong" feedback and the typed text stay visible after checking.
  dictation: { checked: false, correct: false, typed: "" },
};


const $ = (id) => document.getElementById(id);

// --- storage helpers -------------------------------------------------------

function loadProgress() {
  return localStorage.getItem(PROGRESS_KEY) || "null";
}
function saveProgress(json) {
  localStorage.setItem(PROGRESS_KEY, json);
}
function loadSettings() {
  try {
    return JSON.parse(localStorage.getItem(SETTINGS_KEY)) || {};
  } catch {
    return {};
  }
}
function saveSettings(s) {
  // Merge so saving one setting (e.g. level/limit) keeps the others.
  localStorage.setItem(SETTINGS_KEY, JSON.stringify({ ...loadSettings(), ...s }));
}

// Current level filter and daily limit from the home screen controls.
function currentLevel() {
  return $("level").value;
}
function currentLimit() {
  return parseInt($("limit").value, 10);
}

// --- progress backup (save / import) ----------------------------------------

// Save the progress as a .json file. On phones that support it the system
// share sheet is used (so it can go to Files, AirDrop, a chat, ...); otherwise
// the browser downloads the file.
async function exportProgress() {
  let text;
  try {
    text = export_progress_json(loadProgress());
  } catch (e) {
    $("notice").textContent = "保存学习进度失败：" + e;
    return;
  }
  const name = `wortmeister-progress-${new Date().toISOString().slice(0, 10)}.json`;
  const file = new File([text], name, { type: "application/json" });
  try {
    if (navigator.canShare && navigator.canShare({ files: [file] })) {
      await navigator.share({ files: [file], title: name });
      $("notice").textContent = "学习进度已导出。";
      return;
    }
  } catch (e) {
    if (e && e.name === "AbortError") return; // user closed the share sheet
    // Any other error: fall through to the plain download below.
  }
  const url = URL.createObjectURL(file);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  $("notice").textContent = `学习进度已保存为 ${name}`;
}

// Import a backup file and merge it into the current progress.
async function importProgressFile(file) {
  if (!file) return;
  try {
    const text = await file.text();
    const before = Object.keys(JSON.parse(loadProgress() || "null")?.cards || {}).length;
    const merged = import_progress_json(loadProgress(), text);
    saveProgress(merged);
    const after = Object.keys(JSON.parse(merged).cards || {}).length;
    $("notice").textContent =
      `已导入学习进度：新增 ${after - before} 个词，当前共 ${after} 个词。`;
    refreshDueBadge();
  } catch (e) {
    $("notice").textContent = "导入学习进度失败：" + e;
  }
}

// --- speech (German) -------------------------------------------------------

let germanVoice = null;
function pickGermanVoice() {
  const voices = speechSynthesis.getVoices();
  germanVoice =
    voices.find((v) => v.lang && v.lang.toLowerCase().startsWith("de")) || null;
}
function speak(text) {
  if (!("speechSynthesis" in window)) return;
  const u = new SpeechSynthesisUtterance(text);
  u.lang = "de-DE";
  if (germanVoice) u.voice = germanVoice;
  speechSynthesis.cancel();
  speechSynthesis.speak(u);
}

// In learn mode, read the word aloud when a card is shown, if the user turned
// the "auto speak" switch on. (Dictation always plays the word.)
function autoSpeakCurrent() {
  if (state.mode === "dictation") return;
  const word = currentWord();
  if (word && $("autoSpeak").checked) speak(word.german);
}

// --- UI: home --------------------------------------------------------------

function refreshDueBadge() {
  try {
    const summary = JSON.parse(
      due_summary_json(
        state.wordsJson,
        loadProgress(),
        currentLevel(),
        "all",
        currentLimit()
      )
    );
    $("dueBadge").textContent =
      `今日需学习 ${summary.learn} 词 · 待复习 ${summary.review} 词`;
  } catch (e) {
    $("dueBadge").textContent = "";
  }
}

function populateLevels() {
  const levels = JSON.parse(levels_json(state.wordsJson));
  const sel = $("level");
  sel.innerHTML = "";
  for (const lvl of levels) {
    const opt = document.createElement("option");
    opt.value = lvl;
    opt.textContent = lvl === "all" ? "全部" : lvl;
    sel.appendChild(opt);
  }
  const saved = loadSettings();
  if (saved.level && levels.includes(saved.level)) sel.value = saved.level;
}

// --- UI: review ------------------------------------------------------------

function showScreen(which) {
  $("home").classList.toggle("hidden", which !== "home");
  $("review").classList.toggle("hidden", which !== "review");
  $("stats").classList.toggle("hidden", which !== "stats");
}

// --- UI: statistics --------------------------------------------------------

// Compute stats via the Rust core and paint the stats screen. The figures are
// the same as the desktop home dashboard and follow the level / daily limit
// chosen on the home screen.
function openStats() {
  let s;
  try {
    s = JSON.parse(
      stats_json(
        state.wordsJson,
        loadProgress(),
        currentLevel(),
        "all",
        currentLimit()
      )
    );
  } catch (e) {
    $("notice").textContent = "统计计算失败：" + e;
    return;
  }

  const lvl = currentLevel();
  $("stScope").textContent =
    `统计范围：${lvl === "all" ? "全部级别" : lvl} · 每日数量 ${currentLimit()}`;

  $("stTotal").textContent = s.total;
  $("stNew").textContent = s.new;
  $("stDue").textContent = s.due;
  $("stMastered").textContent = s.mastered;
  $("stLearnToday").textContent = s.learn_today;
  $("stReviewsToday").textContent = s.reviews_today;

  $("stAnswers").textContent =
    `累计答对 ${s.total_correct} · 答错 ${s.total_wrong} · 正确率 ${s.accuracy}%`;

  // 7-day review chart (oldest first, today last).
  const chart = $("stChart");
  chart.innerHTML = "";
  const max = Math.max(1, ...s.last7.map((d) => d.count));
  for (const d of s.last7) {
    const row = document.createElement("div");
    row.className = "chart-row";
    const day = document.createElement("span");
    day.className = "day";
    day.textContent = d.date;
    const bar = document.createElement("div");
    bar.className = "bar";
    const fill = document.createElement("div");
    fill.className = "fill";
    fill.style.width = Math.round((d.count / max) * 100) + "%";
    const num = document.createElement("span");
    num.className = "num";
    num.textContent = d.count;
    bar.appendChild(fill);
    bar.appendChild(num);
    row.appendChild(day);
    row.appendChild(bar);
    chart.appendChild(row);
  }

  showScreen("stats");
}


function currentWord() {
  if (state.pos >= state.queue.length) return null;
  return state.byId.get(state.queue[state.pos]);
}

function startSession(mode) {
  state.mode = mode;
  const limit = currentLimit();
  const queueJson = make_queue_json(
    state.wordsJson,
    loadProgress(),
    currentLevel(),
    "all",
    limit
  );
  state.queue = JSON.parse(queueJson);
  state.pos = 0;
  state.snapshots = new Map();
  saveSettings({ level: currentLevel(), limit });

  if (state.queue.length === 0) {
    $("notice").textContent = "今天没有到期词条。可扩大级别范围，或明天再来。";
    return;
  }
  $("notice").textContent = "";
  showScreen("review");
  gotoCard();
}

/// Move to the current card position, resetting per-card state (reveal flag and
/// dictation result). Call this when moving to another card.
function gotoCard() {
  showCard();
  autoSpeakCurrent();
}

function showCard() {
  state.revealed = false;
  state.dictation = { checked: false, correct: false, typed: "" };
  renderCard();
}

// Go back one card. If that card was graded in this round the grade is taken
// back, so a different familiarity level can be chosen.
function goPrev() {
  if (state.pos === 0) return;
  state.pos -= 1;
  const snap = state.snapshots.get(state.pos);
  if (snap) {
    saveProgress(undo_grade_json(loadProgress(), JSON.stringify(snap)));
    state.snapshots.delete(state.pos);
    // Drop the re-queued copy added when this card was graded Again.
    const dup = state.queue.indexOf(state.queue[state.pos], state.pos + 1);
    if (dup !== -1) state.queue.splice(dup, 1);
  }
  gotoCard();
}

// Skip to the next card without grading the current one.
function goNext() {
  if (state.pos >= state.queue.length) return;
  state.pos += 1;
  gotoCard();
}

// Paint the current card from state. This is idempotent and must NOT clear the
// user's typed text or dictation result - those live in state.dictation and are
// only reset by gotoCard() when moving to another card.
function renderCard() {
  const word = currentWord();
  $("prev").disabled = state.pos === 0;
  $("next").disabled = !word;
  if (!word) return renderDone();

  $("counter").textContent = `${state.pos + 1} / ${state.queue.length}`;
  $("speak").classList.remove("hidden");

  const isDictation = state.mode === "dictation";
  // The auto-speak switch only applies to learn mode.
  $("autoSpeakRow").classList.toggle("hidden", isDictation);
  // Before the answer is revealed in dictation, hide the German word.
  const hideWord = isDictation && !state.revealed;

  $("prompt").textContent = hideWord ? "听写：输入你听到的词" : word.german;

  // Answer block (meaning + examples) visible only after reveal.
  $("answer").classList.toggle("hidden", !state.revealed);
  if (state.revealed) {
    $("chinese").textContent = word.chinese;
    $("example").textContent = word.example;
    $("exampleZh").textContent = word.example_zh;
  }

  // Dictation input box: shown throughout dictation mode (input while typing,
  // then kept visible so the user can see what they typed vs. the answer).
  $("dictationBox").classList.toggle("hidden", !isDictation);
  if (isDictation) {
    const inp = $("typed");
    inp.value = state.dictation.typed;
    inp.readOnly = state.dictation.checked; // lock after checking
    const r = $("dictationResult");
    if (state.dictation.checked) {
      r.textContent = state.dictation.correct
        ? "正确 ✓"
        : `不对，正确答案：${word.german}`;
      r.className = "result " + (state.dictation.correct ? "good" : "bad");
    } else {
      r.textContent = "";
      r.className = "result";
    }
  }

  // Auto-play the German word (dictation: before checking; learn: show+play).
  if (isDictation && !state.dictation.checked) {
    speak(word.german);
    setTimeout(() => $("typed").focus(), 50);
  }

  renderControls();
}

function renderControls() {
  const controls = $("controls");
  controls.innerHTML = "";
  controls.classList.remove("single");

  const word = currentWord();
  if (!word) return;

  // Dictation, not yet checked: show the Check button.
  if (state.mode === "dictation" && !state.dictation.checked) {
    controls.classList.add("single");
    controls.appendChild(makeButton("检查", "primary", checkDictation));
    return;
  }

  // Learn mode, answer still hidden: show the Reveal button.
  if (state.mode !== "dictation" && !state.revealed) {
    controls.classList.add("single");
    controls.appendChild(makeButton("显示答案", "primary", () => {
      state.revealed = true;
      renderCard();
    }));
    return;
  }

  // Otherwise (answer revealed): show the four SM-2 grading buttons.
  controls.appendChild(makeButton("Again", "grade-again", () => grade("again")));
  controls.appendChild(makeButton("Hard", "grade-hard", () => grade("hard")));
  controls.appendChild(makeButton("Good", "grade-good", () => grade("good")));
  controls.appendChild(makeButton("Easy", "grade-easy", () => grade("easy")));
}

// Check the dictation answer against the current word using the Rust core's
// lenient comparison, store the result in state and reveal the answer. We save
// the result in state so a re-render keeps the feedback on screen.
function checkDictation() {
  const word = currentWord();
  if (!word) return;
  const typed = $("typed").value;
  const correct = check_answer(word.german, typed);
  state.dictation = { checked: true, correct, typed };
  state.revealed = true;
  renderCard();
}

function grade(g) {
  const word = currentWord();
  if (!word) return;
  const res = JSON.parse(grade_card_json(loadProgress(), word.id, g));
  saveProgress(JSON.stringify(res.progress));
  state.snapshots.set(state.pos, res.snapshot);
  // A lapsed card comes back later in this session.
  if (g === "again") {
    const at = Math.min(state.pos + 1 + 5, state.queue.length);
    state.queue.splice(at, 0, word.id);
  }
  state.pos += 1;
  gotoCard();
}


function renderDone() {
  $("counter").textContent = "";
  $("prompt").innerHTML = '<div class="done"><div class="big">✓</div>本轮完成</div>';
  $("answer").classList.add("hidden");
  $("dictationBox").classList.add("hidden");
  $("speak").classList.add("hidden");
  // Replace the grading buttons with a single OK button that returns home.
  const controls = $("controls");
  controls.innerHTML = "";
  controls.classList.add("single");
  controls.appendChild(makeButton("确定", "primary", () => {
    showScreen("home");
    refreshDueBadge();
  }));
  refreshDueBadge();
}

function makeButton(label, cls, onClick) {
  const b = document.createElement("button");
  b.textContent = label;
  if (cls) b.className = cls;
  b.addEventListener("click", onClick);
  return b;
}

// --- bootstrap -------------------------------------------------------------

async function main() {
  await init(); // load + instantiate the wasm module

  // Load vocabulary CSV (bundled next to index.html).
  try {
    const res = await fetch("vocabulary.csv");
    const csv = await res.text();
    state.wordsJson = parse_words_json(csv);
    state.words = JSON.parse(state.wordsJson);
    state.byId = new Map(state.words.map((w) => [w.id, w]));
  } catch (e) {
    $("notice").textContent = "加载 vocabulary.csv 失败：" + e;
    return;
  }

  populateLevels();

  // Restore saved daily limit.
  const settings = loadSettings();
  if (settings.limit) {
    $("limit").value = settings.limit;
    $("limitValue").textContent = settings.limit;
  }
  refreshDueBadge();

  // Home events.
  $("limit").addEventListener("input", (e) => {
    $("limitValue").textContent = e.target.value;
    refreshDueBadge();
  });
  $("level").addEventListener("change", refreshDueBadge);
  $("startLearn").addEventListener("click", () => startSession("learn"));
  $("startDictation").addEventListener("click", () => startSession("dictation"));
  $("openStats").addEventListener("click", openStats);
  $("exportProgress").addEventListener("click", exportProgress);
  $("importProgress").addEventListener("click", () => $("importFile").click());
  $("importFile").addEventListener("change", async (e) => {
    await importProgressFile(e.target.files[0]);
    e.target.value = ""; // allow importing the same file again
  });

  // Stats screen events.
  $("statsBack").addEventListener("click", () => {
    showScreen("home");
    refreshDueBadge();
  });
  $("resetProgress").addEventListener("click", () => {
    if (confirm("确定清除所有学习进度吗？此操作无法撤销。")) {
      localStorage.removeItem(PROGRESS_KEY);
      openStats();      // repaint with empty stats
      refreshDueBadge();
    }
  });


  // Review events.
  $("back").addEventListener("click", () => {
    showScreen("home");
    refreshDueBadge();
  });
  $("autoSpeak").checked = !!settings.autoSpeak;
  $("autoSpeak").addEventListener("change", (e) => {
    saveSettings({ autoSpeak: e.target.checked });
    if (e.target.checked) autoSpeakCurrent();
  });
  $("prev").addEventListener("click", goPrev);
  $("next").addEventListener("click", goNext);
  $("speak").addEventListener("click", () => {
    const w = currentWord();
    if (w) speak(w.german);
  });
  $("typed").addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      const btn = $("controls").querySelector("button");
      if (btn) btn.click();
    }
  });

  // Global shortcuts on the review screen: Enter/Space reveals the answer in
  // learn mode, 1-4 grade the card once the answer is shown.
  document.addEventListener("keydown", (e) => {
    if ($("review").classList.contains("hidden")) return;
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const tag = e.target && e.target.tagName;
    const inInput = tag === "INPUT" || tag === "TEXTAREA";
    const buttons = $("controls").querySelectorAll("button");
    if ((e.key === "Enter" || e.key === " ") && !inInput && tag !== "BUTTON") {
      if (state.mode !== "dictation" && !state.revealed && buttons[0]) {
        e.preventDefault();
        buttons[0].click();
      }
      return;
    }
    if (/^[1-4]$/.test(e.key) && state.revealed && buttons.length === 4) {
      if (inInput && state.mode === "dictation" && !state.dictation.checked) return;
      e.preventDefault();
      buttons[Number(e.key) - 1].click();
    }
  });

  // Speech voices load asynchronously in some browsers.
  pickGermanVoice();
  if ("speechSynthesis" in window) {
    speechSynthesis.onvoiceschanged = pickGermanVoice;
  }

  console.log("WortMeister core version", version());

  // Register the service worker for offline use (PWA).
  if ("serviceWorker" in navigator) {
    try {
      await navigator.serviceWorker.register("sw.js");
    } catch (e) {
      console.warn("SW registration failed", e);
    }
  }
}

main();
