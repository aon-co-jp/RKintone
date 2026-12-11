#!/usr/bin/env bash
# 変換前後の結果一致を実測する / measure that converted programs print the same as the original.
# 使い方: bash tests/scripts/verify.sh  (cargo build 済み、node・python・rustc、WSL の mojo が要る)
set -u
cd "$(dirname "$0")"
BIN=../../target/debug/rkintone
MOJO=${RKINTONE_MOJO:-/home/norukia/fastapim-mojo/.venv/bin/mojo}
OUT=$(mktemp -d)
fail=0
for case in order:expected.txt arr:expected_arr.txt loop:expected_loop.txt flow:expected_flow.txt str:expected_str.txt onerror:expected_onerror.txt date:expected_date.txt datevba:expected_datevba.txt timefmt:expected_timefmt.txt setdate:expected_setdate.txt named:expected_named.txt tofixed:expected_tofixed.txt round:expected_round.txt parse:expected_parse.txt mathx:expected_mathx.txt power:expected_power.txt; do
IFS=: read -r base expected <<<"$case"
srcs=
[ -f $base.bas ] && srcs=vba:$base.bas:rec_vba.json
# JS の見本がある場合だけ元の JS を node で動かす(On Error は VBA だけ)
if [ -f $base.js ]; then
node run_js.js $base.js "$(cat rec_js.json)" > "$OUT/js_original.txt"
diff -q --strip-trailing-cr $expected "$OUT/js_original.txt" >/dev/null || { echo "DIFF original js $base"; fail=1; }
srcs="$srcs kintone-js:$base.js:rec_js.json"
fi
for src in $srcs; do
  IFS=: read -r from file rec <<<"$src"
  for to in python rust mojo; do
    case $to in python) ext=py;; rust) ext=rs;; mojo) ext=mojo;; esac
    "$BIN" convert-script "$from" "$to" "$file" "$rec" > "$OUT/$from.$ext" || { echo "CONVERT FAIL $from $to"; fail=1; continue; }
    case $to in
      python) python -I "$OUT/$from.$ext" > "$OUT/$base.$from.$to.txt" 2>&1 ;;
      rust) rustc --edition 2021 -o "$OUT/$from.exe" "$OUT/$from.$ext" 2>"$OUT/$from.rustc.txt" && "$OUT/$from.exe" > "$OUT/$base.$from.$to.txt" 2>&1 ;;
      mojo)
        w=$(wslpath -a "$OUT" 2>/dev/null || true)
        win=$(cygpath -w "$OUT/$from.$ext" 2>/dev/null || echo "$OUT/$from.$ext")
        if command -v wsl >/dev/null; then
          lp=$(wsl -e wslpath -a "$win" | tr -d '\r')
          wsl -e bash -c "'$MOJO' run '$lp' 2>/dev/null" > "$OUT/$base.$from.$to.txt"
        else
          "$MOJO" run "$OUT/$from.$ext" > "$OUT/$base.$from.$to.txt" 2>/dev/null
        fi ;;
    esac
    if diff -q --strip-trailing-cr $expected "$OUT/$base.$from.$to.txt" >/dev/null; then echo "OK   $base $from -> $to"; else echo "DIFF $base $from -> $to ($OUT/$base.$from.$to.txt)"; fail=1; fi
  done
done
done
[ $fail = 0 ] && rm -rf "$OUT"
exit $fail
