#!/usr/bin/env bash

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOCK_DIR="/tmp/ui-sdk-cargo.lockdir"

cd "$REPO_ROOT"

acquire_lock() {
    while ! mkdir "$LOCK_DIR" 2>/dev/null; do
        if [[ -r "$LOCK_DIR/pid" ]]; then
            old_pid="$(cat "$LOCK_DIR/pid" 2>/dev/null || true)"
            if [[ "$old_pid" =~ ^[0-9]+$ ]] && kill -0 "$old_pid" 2>/dev/null; then
                sleep 1
                continue
            fi
            if [[ ! "$old_pid" =~ ^[0-9]+$ ]]; then
                sleep 1
                continue
            fi
        else
            sleep 1
            continue
        fi
        rm -f "$LOCK_DIR/pid"
        rmdir "$LOCK_DIR" 2>/dev/null || true
    done
    printf '%s\n' "$$" > "$LOCK_DIR/pid"
}

release_lock() {
    if [[ -r "$LOCK_DIR/pid" ]] &&
        [[ "$(cat "$LOCK_DIR/pid" 2>/dev/null || true)" == "$$" ]]; then
        rm -f "$LOCK_DIR/pid"
        rmdir "$LOCK_DIR" 2>/dev/null || true
    fi
}

acquire_lock
trap release_lock EXIT INT TERM

# Default build artifacts to internal disk (disk0) when caller has not overridden CARGO_TARGET_DIR.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/ui-sdk-target}"

if command -v sccache >/dev/null 2>&1; then
    export RUSTC_WRAPPER
    RUSTC_WRAPPER="$(command -v sccache)"
    export SCCACHE_CACHE_SIZE="${SCCACHE_CACHE_SIZE:-20G}"
fi

skip_checks=false
while [[ $# -gt 0 ]]; do
    case "$1" in
        --skip-checks|--fast)
            skip_checks=true
            shift
            ;;
        *)
            break
            ;;
    esac
done

# Brand-leak hygiene check: ui-sdk/src must remain strictly brand-neutral.
if grep -rniE --include='*.rs' '(monoxus|radix|bits-ui|--bits-|data[-_]bits|\bbits_|base-ui|blitz)' "$REPO_ROOT/src" >/dev/null 2>&1; then
    echo "ERROR: brand-specific string found in ui-sdk/src:" >&2
    grep -rniE --include='*.rs' '(monoxus|radix|bits-ui|--bits-|data[-_]bits|\bbits_|base-ui|blitz)' "$REPO_ROOT/src" >&2
    exit 1
fi

if [[ "$skip_checks" == false ]]; then
    # 1. Pure #![no_std] + alloc check (zero features)
    cargo check --no-default-features --lib
    # 2. #![no_std] + alloc with all non-std features (foundation, agent, primitives, serde)
    cargo check --no-default-features --features "full,serde" --lib
    # 3. Full std + all features
    cargo check --all-features --lib
    # 4. WASM32 host-neutrality check
    cargo check --all-features --target wasm32-unknown-unknown --lib
    # 5. Individual subsystem & complete 47-module primitive feature isolation checks (no_std)
    for feat in \
        agent \
        foundation \
        foundation-overlay \
        foundation-date-time \
        accessible-icon \
        accordion \
        alert-dialog \
        aspect-ratio \
        avatar \
        button \
        calendar \
        carousel \
        checkbox \
        collapsible \
        combobox \
        command \
        context-menu \
        date-field \
        date-picker \
        date-range-field \
        date-range-picker \
        dialog \
        drawer \
        dropdown-menu \
        field \
        hover-card \
        label \
        menu \
        menubar \
        message-scroller \
        meter \
        navigation-menu \
        pagination \
        pin-input \
        popover \
        progress \
        questionnaire \
        radio-group \
        range-calendar \
        rating-group \
        resizable \
        scroll-area \
        select \
        separator \
        slider \
        switch \
        tabs \
        time-field \
        time-range-field \
        toast \
        toggle \
        toggle-group \
        toolbar \
        tooltip \
        visually-hidden
    do
        cargo check --no-default-features --features "$feat" --lib
    done
    # 6. crates.io tarball list check
    cargo package --list --allow-dirty >/dev/null
fi

# 6. Unit & integration tests (both no_std+alloc core and all-features)
cargo test --no-default-features --lib "$@"
cargo test --all-features "$@"

if [[ "$skip_checks" == false ]]; then
    cargo test --doc --all-features
fi
