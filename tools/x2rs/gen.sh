#!/bin/sh
# Regenerate core/src/wa/wagen.rs and core/src/wa/wagen/ from spec.json (only changed files are
# rewritten, so cargo rebuilds just those). The functions it could not translate: gen_err.txt.
set -e
cd "$(dirname "$0")"
WAGEN=../../core/src/wa/wagen
python x2rs.py spec.json "$WAGEN" > wagen_top.rs 2> gen_err.txt
cmp -s wagen_top.rs "$WAGEN.rs" || cp wagen_top.rs "$WAGEN.rs"
rm -f wagen_top.rs
tail -1 gen_err.txt
