#!/bin/bash
# Launch script for Linux (Rust version)

RELEASE=false

# Parse arguments
for arg in "$@"; do
    case $arg in
        --release)
            RELEASE=true
            shift
            ;;
    esac
done

clear

CARGO_CMD="cargo run"
if [ "$RELEASE" = true ]; then
    CARGO_CMD="cargo run --release"
fi

$CARGO_CMD -- \
    --height 3 \
    --width 4 \
    --pixel-size 200 \
    --do-auto-resize-pixels true \
    --iterations-per-cycle 500000 \
    --max-iteration 5 \
    --do-wait-time false \
    --wait-time 2 \
    --do-limit-fps false \
    --fps 5 \
    --do-ident true \
    --ident-size-spaces 4 \
    --do-save-data false \
    --data-save-name "data.json" \
    --do-display-percentage true \
    --percentage-precision 2 \
    --do-gray-colors true \
    --do-display-temp true \
    --display-temp-precision 2 \
    --display-max-temp 255 \
    --display-min-temp 0 \
    --do-limit-display-fps-to-screen-fps false \
    --display-fps 30 \
    --do-display true \
    --load-grid-from-file "None"