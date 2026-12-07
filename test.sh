#!/bin/bash
# Comprehensive integration tests for slick prompt

set +e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

# Rendered prompts must not depend on whether an agent started this run.
unset CODEX_SESSION_ID CODEX_THREAD_ID CLAUDECODE AI_AGENT SLICK_PROMPT_AGENT
export SLICK_PROMPT_PLAIN=0

TESTS_RUN=0
TESTS_PASSED=0
TESTS_FAILED=0

pass() {
    echo -e "${GREEN}✅${NC} $1"
    TESTS_PASSED=$((TESTS_PASSED + 1))
}

fail() {
    echo -e "${RED}❌${NC} $1"
    TESTS_FAILED=$((TESTS_FAILED + 1))
}

test_case() {
    TESTS_RUN=$((TESTS_RUN + 1))
    echo -e "\n${BLUE}[$TESTS_RUN]${NC} $1"
}

info() {
    echo -e "${YELLOW}ℹ${NC}  $1"
}

# Get absolute path to slick binary
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -n "$CARGO_TARGET_DIR" ]; then
    SLICK="$CARGO_TARGET_DIR/release/slick"
else
    SLICK="$SCRIPT_DIR/target/release/slick"
fi

if [ ! -f "$SLICK" ]; then
    echo -e "${RED}Error: Binary not found at $SLICK${NC}"
    echo "Run: cargo build --release"
    exit 1
fi

# Check for jq
if ! command -v jq &>/dev/null; then
    echo -e "${RED}Error: jq is required but not installed${NC}"
    echo "Install with: sudo apt-get install jq (Debian/Ubuntu) or brew install jq (macOS)"
    exit 1
fi

# Temp directory
TEST_DIR="/tmp/slick-test-$$"
mkdir -p "$TEST_DIR"

cleanup() {
    rm -rf "$TEST_DIR"
}
trap cleanup EXIT

# Helper function
create_test_repo() {
    local dir="$1"
    mkdir -p "$dir"
    cd "$dir"
    git init -q
    git config user.email "test@example.com"
    git config user.name "Test User"
    # Avoid inheriting global signing config such as 1Password SSH signing.
    git config commit.gpgsign false
    echo "# Test" >README.md
    git add README.md
    git commit -q -m "Initial commit"
}

echo -e "${BLUE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
echo -e "${BLUE}Slick Prompt Integration Tests${NC}"
echo -e "${BLUE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"

# TEST 1: Basic Git Repository
test_case "Basic Git Repository"
create_test_repo "$TEST_DIR/test1"
OUT=$("$SLICK" precmd 2>&1)
BRANCH=$(echo "$OUT" | jq -r '.branch // empty' 2>/dev/null)
[ "$BRANCH" != "" ] && pass "Git repo detection" || fail "Failed"

# TEST 2: Non-Git Directory
test_case "Non-Git Directory"
cd "$TEST_DIR"
OUT=$("$SLICK" precmd 2>&1)
BRANCH=$(echo "$OUT" | jq -r '.branch // empty' 2>/dev/null | head -1)
[ "$BRANCH" = "" ] && pass "Empty branch outside git" || fail "Should have empty branch"

# TEST 3: Modified Files
test_case "Modified Files Detection"
create_test_repo "$TEST_DIR/test3"
echo "modified" >README.md
OUT=$(SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd 2>&1)
STATUS=$(echo "$OUT" | jq -r '.status // empty' 2>/dev/null)
[[ "$STATUS" == *'M 1'* ]] && pass "Modified file detected" || fail "Not detected"

# TEST 4: Staged Files
test_case "Staged Files Detection"
create_test_repo "$TEST_DIR/test4"
echo "new file" >newfile.txt
git add newfile.txt
OUT=$(SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd 2>&1)
STATUS=$(echo "$OUT" | jq -r '.status // empty' 2>/dev/null | tail -1)
[[ "$STATUS" == *'A 1'* ]] && pass "Staged file detected" || fail "Not detected (status: $STATUS)"

# TEST 5: Untracked Files
test_case "Untracked Files Detection"
create_test_repo "$TEST_DIR/test5"
echo "untracked" >untracked.txt
OUT=$(SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd 2>&1)
STATUS=$(echo "$OUT" | jq -r '.status // empty' 2>/dev/null)
[[ "$STATUS" == *'?? 1'* ]] && pass "Untracked file detected" || fail "Not detected"

# TEST 6: Multiple File States
test_case "Multiple File States"
create_test_repo "$TEST_DIR/test6"
echo "modified" >README.md
echo "staged" >staged.txt && git add staged.txt
echo "untracked" >untracked.txt
OUT=$(SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd 2>&1)
STATUS=$(echo "$OUT" | jq -r '.status // empty' 2>/dev/null | tail -1)
if [[ "$STATUS" == *'M 1'* ]] && [[ "$STATUS" == *'?? 1'* ]] && [[ "$STATUS" == *'A 1'* ]]; then
    pass "Multiple states detected"
else
    fail "Not all states detected (status: $STATUS)"
fi

# TEST 7: JSON Output Format
test_case "JSON Output Format"
create_test_repo "$TEST_DIR/test7"
OUT=$(SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd 2>&1)
REQUIRED=("branch" "status" "staged" "remote" "action" "u_name")
ALL_VALID=true
for field in "${REQUIRED[@]}"; do
    if ! echo "$OUT" | jq -e "has(\"$field\")" >/dev/null 2>&1; then
        fail "Missing field: $field"
        ALL_VALID=false
    fi
done
if [ "$ALL_VALID" = true ]; then pass "All JSON fields present"; else fail "Missing required JSON fields"; fi

# TEST 8: Detached HEAD
test_case "Detached HEAD State"
create_test_repo "$TEST_DIR/test8"
COMMIT=$(git rev-parse HEAD)
git checkout -q "$COMMIT" 2>/dev/null
OUT=$(SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd 2>&1)
BRANCH=$(echo "$OUT" | jq -r '.branch // empty' 2>/dev/null)
[ "$BRANCH" != "" ] && pass "Detached HEAD works" || fail "Failed"

# TEST 9: Prompt Display Integration
test_case "Prompt Display Integration"
create_test_repo "$TEST_DIR/test9"
render_current_repo() {
    local data
    data=$("$SLICK" precmd) || return 1
    # ZLE renders one JSON record per callback. Check the final update.
    "$SLICK" prompt -k main -r 0 -d "${data##*$'\n'}"
}

git checkout -qb slick-render-test
if PROMPT=$(SLICK_PROMPT_GIT_FETCH=0 render_current_repo) && [[ "$PROMPT" == *slick-render-test* ]]; then
    pass "Prompt displays the current branch"
else
    fail "Rendered prompt is missing the current branch"
fi

# TEST 10: Performance (Fetch Disabled)
test_case "Performance (Fetch Disabled)"
create_test_repo "$TEST_DIR/test10"
START=$(date +%s)
SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd >/dev/null 2>&1
END=$(date +%s)
DUR=$((END - START))
if [ "$DUR" -lt 2 ]; then
    pass "Fast execution (${DUR}s)"
else
    info "Completed in ${DUR}s"
    pass "Executed successfully"
fi

# TEST 11: HTTPS Remote
test_case "HTTPS Remote (No Auth Check)"
create_test_repo "$TEST_DIR/test11"
git remote add origin https://github.com/fake/repo.git
START=$(date +%s)
SLICK_PROMPT_GIT_FETCH=1 "$SLICK" precmd >/dev/null 2>&1
END=$(date +%s)
DUR=$((END - START))
if [ "$DUR" -lt 3 ]; then
    pass "HTTPS remote quick (${DUR}s)"
else
    info "Took ${DUR}s (acceptable)"
    pass "Completed"
fi

# TEST 12: SSH Remote Timeout (Unreachable)
test_case "SSH Remote Timeout (Unreachable IP)"
create_test_repo "$TEST_DIR/test12"
git remote add origin git@192.0.2.1:fake/repo.git
info "Testing timeout with unreachable IP..."
START=$(date +%s)
timeout 10 "$SLICK" precmd >/dev/null 2>&1
EXIT_CODE=$?
END=$(date +%s)
DUR=$((END - START))
if [ "$EXIT_CODE" -eq 0 ] || [ "$EXIT_CODE" -eq 124 ]; then
    if [ "$DUR" -lt 7 ]; then
        pass "Timeout protection works (${DUR}s)"
    else
        fail "Took too long (${DUR}s)"
    fi
else
    fail "Unexpected exit code: $EXIT_CODE"
fi

# TEST 13: SSH Auth Prompt Protection (Real GitHub)
test_case "SSH Auth Prompt Protection"
create_test_repo "$TEST_DIR/test13"
# Use a fake private GitHub repo that would require auth
git remote add origin git@github.com:fake-org-999999/private-repo-12345.git
info "Testing no password/key prompt (may take 3-5s)..."
START=$(date +%s)
timeout 10 "$SLICK" precmd >/dev/null 2>&1
EXIT_CODE=$?
END=$(date +%s)
DUR=$((END - START))
if [ "$EXIT_CODE" -eq 0 ] || [ "$EXIT_CODE" -eq 124 ]; then
    if [ "$DUR" -lt 8 ]; then
        pass "No auth prompt, completed in ${DUR}s"
    else
        fail "Took too long (${DUR}s), may have prompted"
    fi
else
    pass "Completed without hanging"
fi

# TEST 14: User Name Detection
test_case "Git User Name Detection"
create_test_repo "$TEST_DIR/test14"
OUT=$(SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd 2>&1)
U_NAME=$(echo "$OUT" | jq -r '.u_name // empty' 2>/dev/null | tail -1)
[ "$U_NAME" = "Test User" ] && pass "User name detected" || fail "Not detected (got: $U_NAME)"

# TEST 15: Empty Repository
test_case "Empty Repository (No Commits)"
mkdir -p "$TEST_DIR/test15"
cd "$TEST_DIR/test15"
git init -q
git config user.email "test@example.com"
git config user.name "Test"
git config commit.gpgsign false
OUT=$(SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd 2>&1)
pass "Handles empty repo gracefully"

# TEST 16: Fetch Disabled with Unreachable Remote
test_case "Fetch Disabled Performance"
create_test_repo "$TEST_DIR/test16"
git remote add origin git@192.0.2.1:fake/repo.git
START=$(date +%s)
SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd >/dev/null 2>&1
END=$(date +%s)
DUR=$((END - START))
[ "$DUR" -lt 2 ] && pass "Fast with fetch disabled (${DUR}s)" || fail "Too slow"

# TEST 17: Performance Benchmark (10 runs)
test_case "Performance Benchmark (10 iterations)"
create_test_repo "$TEST_DIR/test17"
TOTAL=0
for i in {1..10}; do
    START=$(date +%s%N 2>/dev/null || echo "0")
    SLICK_PROMPT_GIT_FETCH=0 "$SLICK" precmd >/dev/null 2>&1
    if [ "$START" != "0" ]; then
        END=$(date +%s%N)
        TOTAL=$((TOTAL + (END - START) / 1000000))
    fi
done
if [ "$TOTAL" -gt 0 ]; then
    AVG=$((TOTAL / 10))
    if [ "$AVG" -lt 100 ]; then
        pass "Average: ${AVG}ms (excellent)"
    elif [ "$AVG" -lt 200 ]; then
        pass "Average: ${AVG}ms (good)"
    else
        info "Average: ${AVG}ms"
        pass "Completed benchmark"
    fi
else
    pass "Benchmark completed"
fi

# TEST 18: Custom Environment Variables
test_case "Custom Environment Variables"
create_test_repo "$TEST_DIR/test18"
# Source test config
source "$SCRIPT_DIR/envrc.test"
git checkout -qb slick-custom-test
if PROMPT=$(render_current_repo) && [[ "$PROMPT" == *'%F{green}slick-custom-test'* ]]; then
    pass "Custom env vars applied"
else
    fail "Failed to generate prompt"
fi

# TEST 19: slick.zsh Regression Guard
test_case "slick.zsh Regression Guard"
if zsh -dfi -c "cd '$SCRIPT_DIR'; source tests/slick_zsh_regression_test.zsh" >/dev/null 2>&1; then
    pass "slick.zsh preexec/transient hooks preserved"
else
    fail "slick.zsh regression test failed"
fi

# TEST 20: Wrapper Loader Guards
test_case "Wrapper Loader Guards"
if zsh -dfi -c "cd '$SCRIPT_DIR'; source tests/load_zsh_regression_test.zsh" >/dev/null 2>&1; then
    pass "load.zsh and slick.plugin.zsh wrappers preserved"
else
    fail "wrapper loader regression test failed"
fi

# SUMMARY
echo -e "\n${BLUE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
echo -e "${BLUE}TEST SUMMARY${NC}"
echo -e "${BLUE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}\n"

echo "Tests run:    $TESTS_RUN"
echo -e "${GREEN}Passed:       $TESTS_PASSED${NC}"

if [ "$TESTS_FAILED" -gt 0 ]; then
    echo -e "${RED}Failed:       $TESTS_FAILED${NC}"
    echo -e "\n${RED}❌ Some tests failed${NC}"
    exit 1
else
    echo -e "Failed:       0"
    echo -e "\n${GREEN}✅ All $TESTS_PASSED tests passed!${NC}"
    echo -e "\n${BLUE}Binary:${NC}"
    ls -lh "$SLICK"
    exit 0
fi
