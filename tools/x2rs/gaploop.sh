#!/bin/sh
# Close generation gaps: regenerate, build the product check (core/tests/lockstep.rs), run it on
# the golden replays whose names contain each of $ONLYS, and add every missing WA function it
# stops at (Gap::Fn) as a root, with the vtable slots that hold it. Up to $1 rounds (default 8).
# Stops on anything else: a mismatch, a function the generator cannot translate, an address
# outside WA.exe's code. Log: gaploop.log.
#   ONLYS="11.13.56 12.24.56" sh tools/x2rs/gaploop.sh 6
set -u
cd "$(dirname "$0")"
TOOLS=$(pwd)
CORE="$TOOLS/../../core"
N=${1:-8}
: > gaploop.log
for i in $(seq 1 "$N"); do
  sh gen.sh 2>> gaploop.log || { echo "generation failed" >> gaploop.log; break; }
  (cd "$CORE" && CARGO_TARGET_DIR=target_hf cargo test --profile fast -q --test lockstep --no-run 2> "$TOOLS/build_err.txt" > /dev/null) \
    || { grep -E "^error" -A5 build_err.txt | head -20 >> gaploop.log; break; }
  BIN=$(ls -t "$CORE"/target_hf/fast/deps/lockstep-*.exe "$CORE"/target_hf/fast/deps/lockstep-* 2>/dev/null | grep -v '\.d$' | head -1)
  new=""
  for o in ${ONLYS:-20}; do
    line=$(ONLY="$o" MAXSECS="${MAXSECS:-150}" NODRAW=1 "$BIN" --nocapture 2>&1 | grep "frames exact" | cut -c1-220)
    echo "round $i $o: $line" >> gaploop.log
    a=$(echo "$line" | grep -oE "Fn\([0-9a-f]+\)" | head -1 | sed -E 's/Fn\(([0-9a-f]+)\)/\1/')
    [ -n "$a" ] && new="$new $a"
  done
  new=$(echo $new | tr ' ' '\n' | sort -u | tr '\n' ' ')
  [ -z "$(echo "$new" | tr -d ' ')" ] && break
  stop=""
  for a in $new; do
    if [ $((0x$a)) -lt $((0x401000)) ] || [ $((0x$a)) -ge $((0x620000)) ]; then echo "not WA code: $a" >> gaploop.log; stop=1; fi
    if grep -q "not generated 0x$a:" gen_err.txt; then echo "untranslatable: $(grep "not generated 0x$a:" gen_err.txt)" >> gaploop.log; stop=1; fi
  done
  [ -n "$stop" ] && break
  python addroots.py --vt $(for a in $new; do printf '0x%s ' "$a"; done) >> gaploop.log
done
echo done >> gaploop.log
