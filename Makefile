APP = target/Harmonic Grid.app
CLAP = target/Harmonic Grid.clap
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

install-clap: check-clap
	mkdir -p "$(CLAP_DIR)"
	ditto "$(CLAP)" "$(CLAP_DIR)/Harmonic Grid.clap"
	codesign --verify --strict "$(CLAP_DIR)/Harmonic Grid.clap"
