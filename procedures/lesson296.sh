git status --short
git log -5 --oneline
git switch --detach "$KNOWN_GOOD_COMMIT"
cargo build --release --locked
