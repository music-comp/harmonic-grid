APP = target/Harmonic Grid.app
CLAP = target/Harmonic Grid.clap
NOTES_CLAP = target/Harmonic Grid Notes.clap
CLAP_DIR ?= $(HOME)/Library/Audio/Plug-Ins/CLAP
.PHONY: app run check clap check-clap check-editor install-clap

app:
	cargo build --locked --release --target-dir target
	mkdir -p "$(APP)/Contents/MacOS"
	cp macos/Info.plist "$(APP)/Contents/"
	cp target/release/harmonic-grid "$(APP)/Contents/MacOS/"
	codesign --force --sign - "$(APP)"

run: app
	open "$(APP)"

check:
	cargo fmt --all --check
	cargo clippy --workspace --locked --all-targets -- -D warnings
	cargo test --workspace --locked

clap:
	cargo build --locked --release --target-dir target -p harmonic-grid-clap
	mkdir -p "$(CLAP)/Contents/MacOS"
	cp macos/CLAP.plist "$(CLAP)/Contents/Info.plist"
	cp target/release/libharmonic_grid_clap.dylib "$(CLAP)/Contents/MacOS/harmonic-grid-clap"
	codesign --force --sign - "$(CLAP)"
	codesign --verify --strict "$(CLAP)"

check-clap: clap
	cargo run --locked --release --target-dir target -p harmonic-grid-clap --example check_clap -- "$(CLAP)"

check-editor: clap
	cargo run --locked --release --target-dir target -p harmonic-grid-clap --example check_clap -- "$(CLAP)" --gui
	cargo run --locked --release --target-dir target -p harmonic-grid-clap --example check_clap -- "$(CLAP)" --gui --keep-registered
	cargo run --locked --release --target-dir target -p harmonic-grid-clap --example check_clap -- "$(CLAP)" --gui --keep-installed

install-clap: check-clap
	mkdir -p "$(CLAP_DIR)"
	ditto "$(CLAP)" "$(CLAP_DIR)/Harmonic Grid.clap"
	codesign --verify --strict "$(CLAP_DIR)/Harmonic Grid.clap"

.PHONY: notes-clap check-notes-clap check-notes-clap-rt
notes-clap:
	cargo build --locked --release --target-dir target -p harmonic-grid-notes-clap
	mkdir -p "$(NOTES_CLAP)/Contents/MacOS"
	cp macos/CLAPNotes.plist "$(NOTES_CLAP)/Contents/Info.plist"
	cp target/release/libharmonic_grid_notes_clap.dylib "$(NOTES_CLAP)/Contents/MacOS/harmonic-grid-notes-clap"
	codesign --force --sign - "$(NOTES_CLAP)"
	codesign --verify --strict "$(NOTES_CLAP)"

check-notes-clap: notes-clap
	cargo run --locked --release -p harmonic-grid-notes-clap --example check_notes -- "$(NOTES_CLAP)"

check-notes-clap-rt:
	cargo build --locked --target-dir target/notes-rt -p harmonic-grid-notes-clap --features rt-check
	mkdir -p "target/notes-rt/Harmonic Grid Notes.clap/Contents/MacOS"
	cp macos/CLAPNotes.plist "target/notes-rt/Harmonic Grid Notes.clap/Contents/Info.plist"
	cp target/notes-rt/debug/libharmonic_grid_notes_clap.dylib "target/notes-rt/Harmonic Grid Notes.clap/Contents/MacOS/harmonic-grid-notes-clap"
	codesign --force --sign - "target/notes-rt/Harmonic Grid Notes.clap"
	codesign --verify --strict "target/notes-rt/Harmonic Grid Notes.clap"
	cargo run --locked --release -p harmonic-grid-notes-clap --example check_notes -- "target/notes-rt/Harmonic Grid Notes.clap"

.PHONY: check-notes-editor
check-notes-editor: notes-clap
	cargo run --locked --release -p harmonic-grid-notes-clap --example check_notes -- "$(NOTES_CLAP)" --gui
	cargo run --locked --release -p harmonic-grid-notes-clap --example check_notes -- "$(NOTES_CLAP)" --gui --keep-registered
	cargo run --locked --release -p harmonic-grid-notes-clap --example check_notes -- "$(NOTES_CLAP)" --gui --keep-installed
