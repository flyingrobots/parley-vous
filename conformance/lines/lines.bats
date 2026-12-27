#!/usr/bin/env bats
# Language-agnostic conformance corpus runner (flyingrobots/parley-vous#226).
#
# Runs the shared `conformance/lines/cases.jsonl` corpus against each package's
# thin runner (TypeScript, Rust, Python) using the contract in
# `conformance/README.md`:
#   - stdout: one `<name><TAB>accepted` or `<name><TAB>refused` line per case
#   - stderr: empty on normal completion
#   - exit:   0 when all cases ran (whatever the verdicts), 2 on runner failure
#
# Environment overrides:
#   PARLEY_VOUS_CONFORMANCE_RUST_BIN  pre-built `conformance_lines` binary
#   PARLEY_VOUS_CONFORMANCE_PY        Python executable (defaults to python3)
#   PARLEY_VOUS_WASM_MODULE           path to `parley_vous_wasm.wasm` for Python
#   PARLEY_VOUS_REQUIRE_WASM=1        fail instead of skipping Python when Wasm/wasmtime is absent

REPO_ROOT="$(cd "${BATS_TEST_DIRNAME}/../.." && pwd)"
CASES_FILE="${REPO_ROOT}/conformance/lines/cases.jsonl"

setup_file() {
  if ! command -v jq >/dev/null 2>&1; then
    echo "jq is required to run conformance/lines/lines.bats" >&2
    return 1
  fi
  if [[ -z "${PARLEY_VOUS_CONFORMANCE_RUST_BIN:-}" ]]; then
    local built="${REPO_ROOT}/target/debug/examples/conformance_lines"
    if [[ ! -x "${built}" ]]; then
      cargo build --quiet --manifest-path "${REPO_ROOT}/Cargo.toml" \
        --package parley-vous --example conformance_lines >&2
    fi
    export PARLEY_VOUS_CONFORMANCE_RUST_BIN="${built}"
  fi
}

# Run a runner command on a cases JSONL file and compare every verdict against `valid`.
# Prints each mismatch and returns non-zero if stderr is non-empty, exit != 0,
# line count differs, order differs, or any verdict differs.
verify_runner() {
  local cases_path="$1"
  shift
  local work
  work="$(mktemp -d "${TMPDIR:-/tmp}/pv-bats-XXXXXX")"
  local actual_out="${work}/actual.tsv"
  local actual_err="${work}/actual.err"
  local expected_out="${work}/expected.tsv"

  local rc=0
  "$@" "${cases_path}" >"${actual_out}" 2>"${actual_err}" || rc=$?
  if [[ "${rc}" -ne 0 ]]; then
    echo "runner exited with status ${rc} (expected 0)" >&2
    cat "${actual_err}" >&2
    return 1
  fi
  if [[ -s "${actual_err}" ]]; then
    echo "runner wrote unexpected stderr:" >&2
    cat "${actual_err}" >&2
    return 1
  fi

  jq -r '.name + "\t" + (if .valid then "accepted" else "refused" end)' "${cases_path}" >"${expected_out}"
  if ! diff -u "${expected_out}" "${actual_out}"; then
    echo "conformance verdict mismatch for: $*" >&2
    return 1
  fi
}

# Flip the first valid=true case in cases.jsonl into valid=false so a runner
# matching the spec must be rejected by verify_runner.
make_flipped_cases() {
  local dest="$1"
  jq -c 'if .name == "zero" then .valid = false else . end' "${CASES_FILE}" >"${dest}"
}

ts_available() {
  [[ -f "${REPO_ROOT}/packages/parley-vous/core/parley-vous.wasm" ]]
}

require_ts_or_skip() {
  if ts_available; then
    return 0
  fi
  if [[ "${PARLEY_VOUS_REQUIRE_WASM:-}" == "1" ]]; then
    echo "PARLEY_VOUS_REQUIRE_WASM=1 but packages/parley-vous/core/parley-vous.wasm is missing" >&2
    return 1
  fi
  skip "TypeScript runner requires staged packages/parley-vous/core/parley-vous.wasm"
}

python_available() {
  local py="${PARLEY_VOUS_CONFORMANCE_PY:-python3}"
  command -v "${py}" >/dev/null 2>&1 || return 1
  "${py}" -c "import wasmtime" >/dev/null 2>&1 || return 1
  if [[ -n "${PARLEY_VOUS_WASM_MODULE:-}" && -f "${PARLEY_VOUS_WASM_MODULE}" ]]; then
    return 0
  fi
  [[ -f "${REPO_ROOT}/packages/parley-emit-py/parley_vous/core/parley_vous_wasm.wasm" ]] && return 0
  return 1
}

require_python_or_skip() {
  if python_available; then
    return 0
  fi
  if [[ "${PARLEY_VOUS_REQUIRE_WASM:-}" == "1" ]]; then
    echo "PARLEY_VOUS_REQUIRE_WASM=1 but Python wasmtime or Wasm core module is missing" >&2
    return 1
  fi
  skip "Python runner requires wasmtime and PARLEY_VOUS_WASM_MODULE (or bundled core)"
}

@test "typescript runner matches conformance/lines/cases.jsonl" {
  require_ts_or_skip
  verify_runner "${CASES_FILE}" bun "${REPO_ROOT}/conformance/runners/ts-lines.ts"
}

@test "rust runner matches conformance/lines/cases.jsonl" {
  verify_runner "${CASES_FILE}" "${PARLEY_VOUS_CONFORMANCE_RUST_BIN}"
}

@test "python runner matches conformance/lines/cases.jsonl" {
  require_python_or_skip
  local py="${PARLEY_VOUS_CONFORMANCE_PY:-python3}"
  verify_runner "${CASES_FILE}" "${py}" "${REPO_ROOT}/conformance/runners/py_lines.py"
}

@test "deliberately wrong expected output fails for typescript runner" {
  require_ts_or_skip
  local flipped="${BATS_TEST_TMPDIR}/flipped-ts.jsonl"
  make_flipped_cases "${flipped}"
  run verify_runner "${flipped}" bun "${REPO_ROOT}/conformance/runners/ts-lines.ts"
  [ "${status}" -ne 0 ]
  [[ "${output}" == *"conformance verdict mismatch"* ]]
}

@test "deliberately wrong expected output fails for rust runner" {
  local flipped="${BATS_TEST_TMPDIR}/flipped-rust.jsonl"
  make_flipped_cases "${flipped}"
  run verify_runner "${flipped}" "${PARLEY_VOUS_CONFORMANCE_RUST_BIN}"
  [ "${status}" -ne 0 ]
  [[ "${output}" == *"conformance verdict mismatch"* ]]
}

@test "deliberately wrong expected output fails for python runner" {
  require_python_or_skip
  local py="${PARLEY_VOUS_CONFORMANCE_PY:-python3}"
  local flipped="${BATS_TEST_TMPDIR}/flipped-py.jsonl"
  make_flipped_cases "${flipped}"
  run verify_runner "${flipped}" "${py}" "${REPO_ROOT}/conformance/runners/py_lines.py"
  [ "${status}" -ne 0 ]
  [[ "${output}" == *"conformance verdict mismatch"* ]]
}

@test "typescript runner exits 2 on missing input file" {
  run bun "${REPO_ROOT}/conformance/runners/ts-lines.ts" "${BATS_TEST_TMPDIR}/does-not-exist.jsonl"
  [ "${status}" -eq 2 ]
}

@test "rust runner exits 2 on missing input file" {
  run "${PARLEY_VOUS_CONFORMANCE_RUST_BIN}" "${BATS_TEST_TMPDIR}/does-not-exist.jsonl"
  [ "${status}" -eq 2 ]
}

@test "python runner exits 2 on missing input file" {
  require_python_or_skip
  local py="${PARLEY_VOUS_CONFORMANCE_PY:-python3}"
  run "${py}" "${REPO_ROOT}/conformance/runners/py_lines.py" "${BATS_TEST_TMPDIR}/does-not-exist.jsonl"
  [ "${status}" -eq 2 ]
}
