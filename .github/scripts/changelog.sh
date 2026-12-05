#!/usr/bin/env bash
# CHANGELOG.md helpers for the release flow.
#   changelog.sh release X.Y.Z   Turn "## Unreleased" into "## X.Y.Z (date)".
#   changelog.sh notes X.Y.Z     Print the body of that version's section.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

command=${1:?Usage: changelog.sh release|notes X.Y.Z}
version=${2:?Usage: changelog.sh release|notes X.Y.Z}
[[ "$version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] ||
    { echo "Expected a stable X.Y.Z version (got $version)." >&2; exit 1; }
file=CHANGELOG.md

case "$command" in
    release)
        if grep -qE "^## ${version//./\\.}( |$)" "$file"; then
            echo "$file already has a section for $version." >&2
            exit 1
        fi
        heading="## $version ($(date -u +%F))"
        updated="$(mktemp)"
        trap 'rm -f -- "$updated"' EXIT
        if [[ "$(grep -m 1 '^## ' "$file")" == "## Unreleased" ]]; then
            awk -v heading="$heading" '
                !done && $0 == "## Unreleased" { print heading; done = 1; next }
                { print }
            ' "$file" >"$updated"
        else
            # Nothing was noted since the last release: the bump only refreshes dependencies.
            { printf '%s\n\n### Changed\n- Updated dependencies.\n\n' "$heading"; cat "$file"; } >"$updated"
        fi
        cat "$updated" >"$file"
        ;;
    notes)
        notes="$(awk -v version="$version" '
            /^## / { inside = ($2 == version); next }
            inside { print }
        ' "$file" | sed -e '/./,$!d')"
        [[ -n "${notes//[[:space:]]/}" ]] ||
            { echo "::error::$file has no notes for $version."; exit 1; }
        printf '%s\n' "$notes"
        ;;
    *)
        echo "Usage: changelog.sh release|notes X.Y.Z" >&2
        exit 1
        ;;
esac
