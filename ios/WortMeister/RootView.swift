//
//  RootView.swift
//  Home screen: pick a level + daily limit, start a learn or dictation session,
//  and jump into the review flow. Mirrors the desktop app's Home mode.
//

import SwiftUI
import UniformTypeIdentifiers

struct RootView: View {
    @EnvironmentObject var store: Store
    @State private var mode: ReviewView.Mode = .learn
    @State private var confirmReset = false
    @State private var exporting = false
    @State private var importing = false
    @State private var backupDoc = BackupDocument()

    var body: some View {
        NavigationStack {
            Form {
                Section("Filter") {
                    Picker("Level", selection: $store.level) {
                        ForEach(store.levels, id: \.self) { lvl in
                            Text(lvl == "all" ? "All" : lvl).tag(lvl)
                        }
                    }
                    Stepper("Daily limit: \(store.dailyLimit)",
                            value: $store.dailyLimit, in: 5...100, step: 5)
                }

                Section("Study") {
                    NavigationLink {
                        startAndShow(.learn)
                    } label: {
                        Label("Learn cards", systemImage: "rectangle.on.rectangle")
                    }
                    NavigationLink {
                        startAndShow(.dictation)
                    } label: {
                        Label("Dictation", systemImage: "pencil.and.scribble")
                    }
                }

                if !store.notice.isEmpty {
                    Section("Notice") {
                        Text(store.notice).foregroundStyle(.secondary)
                    }
                }

                Section {
                    Text("\(store.words.count) words loaded")
                        .foregroundStyle(.secondary)
                }

                Section("Backup") {
                    Button {
                        backupDoc = store.makeBackupDocument()
                        exporting = true
                    } label: {
                        Label("Save learning progress",
                              systemImage: "square.and.arrow.up")
                    }
                    Button {
                        importing = true
                    } label: {
                        Label("Import learning progress",
                              systemImage: "square.and.arrow.down")
                    }
                }

                Section {
                    Button("Clear learning progress", role: .destructive) {
                        confirmReset = true
                    }
                }
            }
            .navigationTitle("WortMeister")
            .fileExporter(
                isPresented: $exporting,
                document: backupDoc,
                contentType: .json,
                defaultFilename: "wortmeister-progress"
            ) { result in
                if case .failure(let e) = result {
                    store.notice = "Save failed: \(e.localizedDescription)"
                } else {
                    store.notice = "Progress saved."
                }
            }
            .fileImporter(
                isPresented: $importing,
                allowedContentTypes: [.json]
            ) { result in
                switch result {
                case .success(let url): store.importBackup(from: url)
                case .failure(let e):
                    store.notice = "Import failed: \(e.localizedDescription)"
                }
            }
            .confirmationDialog(
                "Clear all learning progress? This cannot be undone.",
                isPresented: $confirmReset,
                titleVisibility: .visible
            ) {
                Button("Clear progress", role: .destructive) {
                    store.resetProgress()
                }
                Button("Cancel", role: .cancel) {}
            }
        }
    }

    /// Build the queue for `mode` then present the review view.
    private func startAndShow(_ mode: ReviewView.Mode) -> some View {
        store.startSession()
        return ReviewView(mode: mode)
    }
}
