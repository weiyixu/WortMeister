//
//  Store.swift
//  Observable app state for the SwiftUI UI. Holds the vocabulary + progress,
//  drives the Rust core for queue building / grading / dictation checking,
//  and persists progress to the app sandbox (Documents directory).
//
//  iOS sandbox note: unlike the desktop app (which reads/writes files next to
//  the executable), iOS apps may only write inside their container. We bundle
//  vocabulary.csv as a read-only resource and store progress.json in
//  Documents.
//

import Foundation
import AVFoundation

@MainActor
final class Store: ObservableObject {
    @Published var words: [Word] = []
    @Published var progress: ProgressFile = .empty
    @Published var levels: [String] = ["all"]

    @Published var level: String = "all"
    @Published var dailyLimit: Int = 20

    @Published var queue: [String] = []    // word IDs for today's session
    @Published var pos: Int = 0
    @Published var revealed = false
    @Published var notice: String = ""

    /// Grades made in the current round, by queue position, so "previous" can
    /// take a grade back and let the user pick another familiarity level.
    private var snapshots: [Int: GradeSnapshot] = [:]

    private let speech = AVSpeechSynthesizer()

    private var progressURL: URL {
        let docs = FileManager.default.urls(
            for: .documentDirectory, in: .userDomainMask)[0]
        return docs.appendingPathComponent("progress.json")
    }

    /// Current card's word, or nil when the queue is finished.
    var currentWord: Word? {
        guard pos < queue.count else { return nil }
        let id = queue[pos]
        return words.first { $0.id == id }
    }

    // MARK: - Lifecycle

    /// Load bundled vocabulary and any saved progress. Call once at launch.
    func bootstrap() {
        loadProgress()
        loadWords()
    }

    private func loadWords() {
        guard let url = Bundle.main.url(
                forResource: "vocabulary", withExtension: "csv"),
              let csv = try? String(contentsOf: url, encoding: .utf8)
        else {
            notice = "vocabulary.csv not found in app bundle."
            return
        }
        do {
            words = try WortMeisterCore.parseWords(csv: csv)
            levels = try WortMeisterCore.levels(words: words)
        } catch {
            notice = error.localizedDescription
        }
    }

    private func loadProgress() {
        guard let data = try? Data(contentsOf: progressURL) else { return }
        if let p = try? JSONDecoder().decode(ProgressFile.self, from: data) {
            progress = p
        }
    }

    private func saveProgress() {
        if let data = try? JSONEncoder().encode(progress) {
            try? data.write(to: progressURL, options: .atomic)
        }
    }

    // MARK: - Session

    /// Build today's queue from the current filter and daily limit.
    func startSession() {
        do {
            queue = try WortMeisterCore.makeQueue(
                words: words, progress: progress,
                level: level, dailyLimit: dailyLimit)
            pos = 0
            snapshots = [:]
            revealed = false
            notice = queue.isEmpty
                ? "No cards due today. Widen the filter or come back tomorrow."
                : ""
        } catch {
            notice = error.localizedDescription
        }
    }

    /// Grade the current card, persist progress and advance.
    func grade(_ g: Grade) {
        guard let word = currentWord else { return }
        do {
            let r = try WortMeisterCore.gradeWithSnapshot(
                progress: progress, wordID: word.id, grade: g)
            progress = r.progress
            snapshots[pos] = r.snapshot
            saveProgress()
            // A lapsed card comes back later in this session.
            if g == .again {
                let at = min(pos + 1 + 5, queue.count)
                queue.insert(word.id, at: at)
            }
        } catch {
            notice = error.localizedDescription
        }
        pos += 1
        revealed = false
    }

    /// Go back one card. If it was graded in this round, that grade is taken
    /// back so a different familiarity level can be chosen.
    func goPrev() {
        guard pos > 0 else { return }
        pos -= 1
        if let snap = snapshots.removeValue(forKey: pos) {
            // Drop the re-queued copy added when this card was graded Again.
            if pos + 1 < queue.count,
               let i = queue[(pos + 1)...].firstIndex(of: queue[pos]) {
                queue.remove(at: i)
            }
            do {
                progress = try WortMeisterCore.undoGrade(
                    progress: progress, snapshot: snap)
                saveProgress()
            } catch {
                notice = error.localizedDescription
            }
        }
        revealed = false
    }

    /// Skip to the next card without grading the current one.
    func goNext() {
        guard pos < queue.count else { return }
        pos += 1
        revealed = false
    }

    /// Backup file contents for the progress exporter (empty on failure).
    func makeBackupDocument() -> BackupDocument {
        do {
            return BackupDocument(
                text: try WortMeisterCore.exportProgress(progress))
        } catch {
            notice = error.localizedDescription
            return BackupDocument()
        }
    }

    /// Merge a backup file picked by the user into the current progress.
    func importBackup(from url: URL) {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        do {
            let text = try String(contentsOf: url, encoding: .utf8)
            let before = progress.cards.count
            progress = try WortMeisterCore.importProgress(
                progress: progress, text: text)
            saveProgress()
            queue = []
            pos = 0
            snapshots = [:]
            notice = "Progress imported: \(progress.cards.count - before) new "
                + "words, \(progress.cards.count) in total."
        } catch {
            notice = "Import failed: \(error.localizedDescription)"
        }
    }

    /// Delete all learning progress and end the current round.
    func resetProgress() {
        progress = .empty
        snapshots = [:]
        queue = []
        pos = 0
        revealed = false
        saveProgress()
        notice = "Progress cleared."
    }

    /// Lenient dictation check against the current card's German word.
    func checkDictation(_ typed: String) -> Bool {
        guard let word = currentWord else { return false }
        return (try? WortMeisterCore.checkAnswer(
            expected: word.german, actual: typed)) ?? false
    }

    // MARK: - Speech (native iOS TTS, replaces the desktop `tts` crate)

    /// Speak the given German text using AVSpeechSynthesizer with a de-DE voice.
    func speak(_ text: String) {
        let utterance = AVSpeechUtterance(string: text)
        utterance.voice = AVSpeechSynthesisVoice(language: "de-DE")
        speech.stopSpeaking(at: .immediate)
        speech.speak(utterance)
    }
}
