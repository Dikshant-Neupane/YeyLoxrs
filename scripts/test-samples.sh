#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# Use cargo run in quiet mode so cargo build/run lines do not appear in output.
RUN_CMD="cargo run --quiet --"

# helper: run test case and assert exit code and stdout (or error)
run_case() {
  name="$1"
  file="samples/${name}.lox"
  expected="$2"      # "OK" or "ERR"
  exp_code=${3:-0}   # expected exit code

  echo "---- Running: $name ----"

  # run and capture stdout+stderr and exit code
  output="$($RUN_CMD run "$file" 2>&1)"
  rc=$?

  echo "Exit code: $rc"
  echo "Output:"
  printf "%s\n" "$output"
  echo "--------------------------------"

  if [ "$expected" = "OK" ]; then
    if [ $rc -ne 0 ]; then
      echo "FAILED: expected success(0) but got $rc"
      return 1
    fi
  else
    if [ $rc -eq 0 ]; then
      echo "FAILED: expected error, but got exit 0"
      return 1
    fi
  fi

  # For positive tests, check exact expected lines by comparing only the program output.
  case "$name" in
    closure-late-var)
      printf "global\nglobal\n" | diff -u - <(printf "%s\n" "$output") >/dev/null || {
        echo "FAILED: output mismatch for $name"
        return 1
      }
      ;;
    print-modify)
      printf "46\n65\n33\n" | diff -u - <(printf "%s\n" "$output") >/dev/null || {
        echo "FAILED: output mismatch for $name"
        return 1
      }
      ;;
    method-rebind)
      printf "Woof\nCat\n" | diff -u - <(printf "%s\n" "$output") >/dev/null || {
        echo "FAILED: output mismatch for $name"
        return 1
      }
      ;;
    baz-inherit)
      printf "from bar\nfrom world\nfrom baz\n" | diff -u - <(printf "%s\n" "$output") >/dev/null || {
        echo "FAILED: output mismatch for $name"
        return 1
      }
      ;;
    var-redeclare-global-allowed)
      printf "value\n" | diff -u - <(printf "%s\n" "$output") >/dev/null || {
        echo "FAILED: output mismatch for $name"
        return 1
      }
      ;;
    # We expect a non-zero exit; to-do: specific err message check.
    var-redeclare-local-error)
      true
      ;;
    unterminated-string)
      true
      ;;
    clock-wrong-arity)
      true
      ;;
    *)
      # no checks
      true
      ;;
  esac

  echo "PASS: $name"
  return 0
}

# list of tests to run (name, expected, expected_exit_code)
tests=(
  "closure-late-var OK 0"
  "print-modify OK 0"
  "method-rebind OK 0"
  "baz-inherit OK 0"
  "var-redeclare-global-allowed OK 0"
  "var-redeclare-local-error ERR 65"
  "unterminated-string ERR 65"
  "clock-wrong-arity ERR 70"
)

fail=0
for t in "${tests[@]}"; do
  name=$(echo "$t" | awk '{print $1}')
  expect=$(echo "$t" | awk '{print $2}')
  code=$(echo "$t" | awk '{print $3}')
  if ! run_case "$name" "$expect" "$code"; then
    fail=1
  fi
done

if [ $fail -ne 0 ]; then
  echo "SOME TESTS FAILED"
  exit 1
fi

echo "ALL TESTS PASSED"
exit 0