APP = target/Harmonic Grid.app
.PHONY: app run check

app:
	cargo build --locked --release --target-dir target
	mkdir -p "$(APP)/Contents/MacOS"
	cp macos/Info.plist "$(APP)/Contents/"
	cp target/release/harmonic-grid "$(APP)/Contents/MacOS/"
	codesign --force --sign - "$(APP)"

run: app
	open "$(APP)"

check:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked
