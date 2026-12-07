#!/usr/bin/env bash
# Simulate an editor saving changelog changes during each test gate.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
for phase in baseline candidate; do
    repo="$temp/$phase"
    git init -q -b sandbox "$repo"
    cd "$repo"
    mkdir -p src .justfiles bin
    cp "$root/.justfiles/release.just" .justfiles/
    cat > Cargo.toml <<'TOML'
[package]
name = "bump-fixture"
version = "0.1.0"
edition = "2024"
TOML
    touch src/lib.rs CHANGELOG.md
    cargo generate-lockfile --offline
    cat > .justfile <<'JUST'
import '.justfiles/release.just'
export RELEASE_BUMP_FILES := "CHANGELOG.md"
_release-bump-metadata version:
    @echo "candidate" >> CHANGELOG.md
test:
    #!/bin/bash
    set -eu
    if [[ "$PHASE" == baseline || -f "$EDITOR_REPO/../tested-$PHASE" ]]; then
        echo staged >> "$EDITOR_REPO/CHANGELOG.md"
        git -C "$EDITOR_REPO" add CHANGELOG.md
        echo unstaged >> "$EDITOR_REPO/CHANGELOG.md"
        exit 1
    fi
    touch "$EDITOR_REPO/../tested-$PHASE"
JUST
    cat > bin/cargo-set-version <<'STUB'
#!/bin/sh
sed 's/version = "0.1.0"/version = "0.1.1"/' Cargo.toml > manifest.tmp
mv manifest.tmp Cargo.toml
STUB
    chmod +x bin/cargo-set-version
    git add .
    git -c user.name=Test -c user.email=test@example.org commit -qm initial --no-gpg-sign
    git remote add origin "$repo"
    log="$temp/$phase.log"
    if PHASE=$phase EDITOR_REPO=$repo PATH="$repo/bin:$PATH" just bump >"$log" 2>&1; then
        cat "$log" >&2
        echo "Expected the $phase test gate to reject the bump" >&2
        exit 1
    fi
    if [[ "$(git show :CHANGELOG.md)" != staged || "$(cat CHANGELOG.md)" != $'staged\nunstaged' ]] ||
        ! git diff --exit-code HEAD -- Cargo.toml Cargo.lock; then
        cat "$log" >&2
        echo "The failed $phase test gate did not preserve the expected files" >&2
        exit 1
    fi
    echo "Passed: failed $phase gate preserved the staged and unstaged changes"
done
