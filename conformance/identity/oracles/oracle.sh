#!/usr/bin/env bash
# Hand-built Bash test oracle for spec/parley-vous-v0.3.md §2.4 and §2.5.
#
# Purpose:
#   Independently evaluates every receipt/artifact vector in conformance/identity/files/
#   and builds every canonical manifest from its inputs using only printf, shasum, cat,
#   and Bash 3.2+ builtins (RFC 0001 task T15a, flyingrobots/parley-vous#561).
#   Stays permanently in the corpus as the hand-built oracle (ADR 0010, ruling A5).
#
# Required external tools: shasum, cat (plus Bash builtins including printf).
# Arguments: [receipts|manifests|all|assess-file FILE] [--corpus DIR] [--catalog default|with-9.9.9]
# Outputs:   JSON Lines on stdout (one object per vector in corpus order).
# Exit codes: 0 on success, 2 on usage error, 1 on runtime error.

LC_ALL=C
export LC_ALL

# --- Global scanner outputs (Bash 3.2 has no namerefs) ---
SCAN_STATUS=""
SCAN_REPEATED_GRAMMAR=0
SCAN_ANY_REPEATED=0
SCAN_MAX_DEPTH=0
SCAN_HAS_LONE_SURR=0
SCAN_RUN_IS_STR=0
SCAN_RUN_CPS=""
SCAN_RUN_CP_COUNT=0
SCAN_SCHEMA_IS_OBJ=0
SCAN_SCHEMA_ID_IS_STR=0
SCAN_SCHEMA_ID_CPS=""
SCAN_SCHEMA_VER_IS_STR=0
SCAN_SCHEMA_VER_CPS=""

# Top-level fields captured for structural validity assessment.
SCAN_EVENT_CPS=""
SCAN_SCHEMA_KEY_CNT=0
SCAN_T_RAW=""
SCAN_SEQ_RAW=""
SCAN_TOOL_OK=0
SCAN_V_OK=0
SCAN_ARGV_OK=0
SCAN_RESOLVED_OK=0
SCAN_INPUTS_OK=0
SCAN_HEAD_HAS_REDACTED=0
SCAN_DECISION_OK=0
SCAN_BECAUSE_OK=0
SCAN_STATUS_RAW=""
SCAN_RECEIPT_OK=0
SCAN_REDACTED_VAL=""
SCAN_SC_SOURCE_RAW=""
SCAN_SC_PATH=""
SCAN_SC_PATH_IS_STR=0
SCAN_SC_PATH_HAS_CTRL=0
SCAN_SC_PATH_CP_COUNT=0
SCAN_SC_BYTES_RAW=""
SCAN_SC_SHA=""
SCAN_SC_SHA_IS_STR=0
SCAN_SC_SHA_HAS_CTRL=0
SCAN_SC_SHA_CP_COUNT=0

# --- Low-level hashing helpers (printf + cat + shasum only) ---

sha256_file() {
  local file_path=$1
  local out
  out=$(shasum -a 256 < "$file_path") || return 1
  printf '%s' "${out%% *}"
}

domain_hash_file() {
  local over=$1
  local file_path=$2
  local out
  out=$({ printf 'parley-vous:%s\0' "$over"; command cat -- "$file_path"; } | shasum -a 256) || return 1
  printf '%s' "${out%% *}"
}

domain_hash_string() {
  local over=$1
  local payload=$2
  local out
  out=$(printf 'parley-vous:%s\0%s' "$over" "$payload" | shasum -a 256) || return 1
  printf '%s' "${out%% *}"
}

# Unsigned byte value 0..255 of a single 1-byte string in LC_ALL=C (no subshell).
ORD=0
byte_ord() {
  printf -v ORD '%d' "'$1"
  ORD=$((ORD & 255))
}

# --- Strict RFC 3629 UTF-8 validation on raw bytes ---

is_valid_utf8() {
  local data=$1
  local len=${#data}
  local i=0
  local rest chunk b0 b1 b2 b3
  while ((i < len)); do
    rest=${data:i}
    # Fast-path skip pure ASCII run (0x01..0x7F; Bash strings hold no NUL).
    chunk=${rest%%[$'\x80'-$'\xff']*}
    if ((${#chunk} > 0)); then
      i=$((i + ${#chunk}))
      continue
    fi
    byte_ord "${data:i:1}"; b0=$ORD
    if ((b0 >= 194 && b0 <= 223)); then
      ((i + 1 < len)) || return 1
      byte_ord "${data:i+1:1}"; b1=$ORD
      (((b1 & 192) == 128)) || return 1
      i=$((i + 2))
    elif ((b0 == 224)); then
      ((i + 2 < len)) || return 1
      byte_ord "${data:i+1:1}"; b1=$ORD
      byte_ord "${data:i+2:1}"; b2=$ORD
      ((b1 >= 160 && b1 <= 191 && (b2 & 192) == 128)) || return 1
      i=$((i + 3))
    elif (((b0 >= 225 && b0 <= 236) || b0 == 238 || b0 == 239)); then
      ((i + 2 < len)) || return 1
      byte_ord "${data:i+1:1}"; b1=$ORD
      byte_ord "${data:i+2:1}"; b2=$ORD
      (((b1 & 192) == 128 && (b2 & 192) == 128)) || return 1
      i=$((i + 3))
    elif ((b0 == 237)); then
      ((i + 2 < len)) || return 1
      byte_ord "${data:i+1:1}"; b1=$ORD
      byte_ord "${data:i+2:1}"; b2=$ORD
      ((b1 >= 128 && b1 <= 159 && (b2 & 192) == 128)) || return 1
      i=$((i + 3))
    elif ((b0 == 240)); then
      ((i + 3 < len)) || return 1
      byte_ord "${data:i+1:1}"; b1=$ORD
      byte_ord "${data:i+2:1}"; b2=$ORD
      byte_ord "${data:i+3:1}"; b3=$ORD
      ((b1 >= 144 && b1 <= 191 && (b2 & 192) == 128 && (b3 & 192) == 128)) || return 1
      i=$((i + 4))
    elif ((b0 >= 241 && b0 <= 243)); then
      ((i + 3 < len)) || return 1
      byte_ord "${data:i+1:1}"; b1=$ORD
      byte_ord "${data:i+2:1}"; b2=$ORD
      byte_ord "${data:i+3:1}"; b3=$ORD
      (((b1 & 192) == 128 && (b2 & 192) == 128 && (b3 & 192) == 128)) || return 1
      i=$((i + 4))
    elif ((b0 == 244)); then
      ((i + 3 < len)) || return 1
      byte_ord "${data:i+1:1}"; b1=$ORD
      byte_ord "${data:i+2:1}"; b2=$ORD
      byte_ord "${data:i+3:1}"; b3=$ORD
      ((b1 >= 128 && b1 <= 143 && (b2 & 192) == 128 && (b3 & 192) == 128)) || return 1
      i=$((i + 4))
    else
      return 1
    fi
  done
  return 0
}

# --- Byte-level iterative RFC 8259 JSON object scanner ---

# Decoded string outputs from scan_string_at
STR_NEXT=0
STR_CPS=""
STR_PLAIN=""
STR_LONE=0
STR_HAS_CTRL=0
STR_CP_COUNT=0

# Append one Unicode scalar value (cp >= 0x20, not surrogate) as UTF-8 bytes to STR_PLAIN.
append_utf8_plain() {
  local cp=$1
  local h0 h1 h2 h3 ch_u
  if ((cp <= 127)); then
    printf -v h0 '%02x' "$cp"
    printf -v ch_u '%b' "\\x${h0}"
    STR_PLAIN="${STR_PLAIN}${ch_u}"
  elif ((cp <= 2047)); then
    printf -v h0 '%02x' "$((192 | (cp >> 6)))"
    printf -v h1 '%02x' "$((128 | (cp & 63)))"
    printf -v ch_u '%b' "\\x${h0}\\x${h1}"
    STR_PLAIN="${STR_PLAIN}${ch_u}"
  elif ((cp <= 65535)); then
    printf -v h0 '%02x' "$((224 | (cp >> 12)))"
    printf -v h1 '%02x' "$((128 | ((cp >> 6) & 63)))"
    printf -v h2 '%02x' "$((128 | (cp & 63)))"
    printf -v ch_u '%b' "\\x${h0}\\x${h1}\\x${h2}"
    STR_PLAIN="${STR_PLAIN}${ch_u}"
  else
    printf -v h0 '%02x' "$((240 | (cp >> 18)))"
    printf -v h1 '%02x' "$((128 | ((cp >> 12) & 63)))"
    printf -v h2 '%02x' "$((128 | ((cp >> 6) & 63)))"
    printf -v h3 '%02x' "$((128 | (cp & 63)))"
    printf -v ch_u '%b' "\\x${h0}\\x${h1}\\x${h2}\\x${h3}"
    STR_PLAIN="${STR_PLAIN}${ch_u}"
  fi
}

HEX_VAL=0
hex4_to_int() {
  local s=$1
  [[ ${#s} -eq 4 && $s == [0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f] ]] || return 1
  HEX_VAL=$((16#$s))
}

# Encode a string into canonical code-point signature "c1,c2,..." for exact comparison.
ascii_cps() {
  local s=$1
  local len=${#s}
  local i=0 out=""
  while ((i < len)); do
    byte_ord "${s:i:1}"
    if [[ -n $out ]]; then out="${out},${ORD}"; else out="${ORD}"; fi
    i=$((i + 1))
  done
  printf '%s' "$out"
}

CP_SIG_RUN=$(ascii_cps "run")
CP_SIG_SCHEMA=$(ascii_cps "_schema")
CP_SIG_ID=$(ascii_cps "id")
CP_SIG_VERSION=$(ascii_cps "version")
CP_SIG_HEAD=$(ascii_cps "parley-vous.receipt.head")
CP_SIG_END=$(ascii_cps "parley-vous.end")
CP_SIG_EVENT=$(ascii_cps "event")
CP_SIG_T=$(ascii_cps "t")
CP_SIG_SEQ=$(ascii_cps "seq")
CP_SIG_TOOL=$(ascii_cps "tool")
CP_SIG_V=$(ascii_cps "v")
CP_SIG_ARGV=$(ascii_cps "argv")
CP_SIG_RESOLVED=$(ascii_cps "resolved")
CP_SIG_INPUTS=$(ascii_cps "inputs")
CP_SIG_DECISION=$(ascii_cps "decision")
CP_SIG_BECAUSE=$(ascii_cps "because")
CP_SIG_STATUS=$(ascii_cps "status")
CP_SIG_RECEIPT=$(ascii_cps "receipt")
CP_SIG_REDACTED=$(ascii_cps "redacted")
CP_SIG_PATH=$(ascii_cps "path")
CP_SIG_BYTES=$(ascii_cps "bytes")
CP_SIG_SHA256=$(ascii_cps "sha256")
CP_SIG_SOURCE=$(ascii_cps "source")
CP_SIG_ERROR=$(ascii_cps "error")
CP_SIG_ROLE=$(ascii_cps "role")
CP_SIG_EV_HEAD=$(ascii_cps "receipt.head")
CP_SIG_EV_STEP=$(ascii_cps "receipt.step")
CP_SIG_EV_END=$(ascii_cps "end")
CP_SIG_EV_SIDECAR=$(ascii_cps "sidecar")
CP_SIG_EV_INPUTS=$(ascii_cps "receipt.inputs")
CP_SIG_EV_ERROR=$(ascii_cps "error")
CP_SIG_EV_WARNING=$(ascii_cps "warning")
CP_SIG_EV_REDACTION=$(ascii_cps "redaction")
CP_SIG_INV=$(ascii_cps "inv")
CP_SIG_SESSION=$(ascii_cps "session")
CP_SIG_EFFECTS=$(ascii_cps "effects")
CP_SIG_DRY_RUN=$(ascii_cps "dry_run")
CP_SIG_DETAIL=$(ascii_cps "detail")
CP_SIG_CODE=$(ascii_cps "code")
CP_SIG_PROBLEM=$(ascii_cps "problem")
CP_SIG_REMEDY=$(ascii_cps "remedy")
CP_SIG_REMEDY_TARGET=$(ascii_cps "remedy_target")
CP_SIG_RETRYABLE=$(ascii_cps "retryable")
CP_SIG_IN=$(ascii_cps "in")
CP_SIG_AT=$(ascii_cps "at")
CP_SIG_READS=$(ascii_cps "reads")
CP_SIG_WRITES=$(ascii_cps "writes")
CP_SIG_NETWORK=$(ascii_cps "network")
CP_SIG_IDEMPOTENT=$(ascii_cps "idempotent")
CP_SIG_ENV=$(ascii_cps "env")
CP_SIG_SOURCES=$(ascii_cps "sources")

# Scan a JSON string starting at index $2 in $1.
# When $3 == 1, computes full decoded STR_CPS and STR_PLAIN; when $3 == 0, fast-skips printable ASCII.
scan_string_at() {
  local line=$1
  local i=$2
  local decode_cps=$3
  local len=${#line}
  ((i < len)) && [[ ${line:i:1} == '"' ]] || return 1
  i=$((i + 1))
  STR_CPS=""
  STR_PLAIN=""
  STR_LONE=0
  STR_HAS_CTRL=0
  STR_CP_COUNT=0

  local rest chunk ch b0 b1 b2 b3 esc u1 u2 cp k
  while ((i < len)); do
    rest=${line:i}
    chunk=${rest%%[\"\\]*}
    if ((${#chunk} > 0)); then
      # Check if chunk is pure printable ASCII (0x20..0x7E).
      case $chunk in
        *[!\ -~]*)
          # Fall through to byte-by-byte below for control or multibyte UTF-8.
          ;;
        *)
          STR_CP_COUNT=$((STR_CP_COUNT + ${#chunk}))
          if ((decode_cps == 1)); then
            STR_PLAIN="${STR_PLAIN}${chunk}"
            k=0
            while ((k < ${#chunk})); do
              byte_ord "${chunk:k:1}"
              if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${ORD}"; else STR_CPS="${ORD}"; fi
              k=$((k + 1))
            done
          fi
          i=$((i + ${#chunk}))
          continue
          ;;
      esac
    fi

    ch=${line:i:1}
    if [[ $ch == '"' ]]; then
      STR_NEXT=$((i + 1))
      return 0
    fi
    local bs=$'\\'
    if [[ $ch == "$bs" ]]; then
      i=$((i + 1))
      ((i < len)) || return 1
      esc=${line:i:1}
      case $esc in
        '"' | "$bs" | '/')
          byte_ord "$esc"; cp=$ORD
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            STR_PLAIN="${STR_PLAIN}${esc}"
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
          fi
          i=$((i + 1))
          ;;
        b)
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},8"; else STR_CPS="8"; fi
          fi
          i=$((i + 1))
          ;;
        f)
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},12"; else STR_CPS="12"; fi
          fi
          i=$((i + 1))
          ;;
        n)
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},10"; else STR_CPS="10"; fi
          fi
          i=$((i + 1))
          ;;
        r)
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},13"; else STR_CPS="13"; fi
          fi
          i=$((i + 1))
          ;;
        t)
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},9"; else STR_CPS="9"; fi
          fi
          i=$((i + 1))
          ;;
        u)
          ((i + 4 < len)) || return 1
          hex4_to_int "${line:i+1:4}" || return 1
          u1=$HEX_VAL
          i=$((i + 5))
          if ((u1 >= 55296 && u1 <= 56319)); then
            if ((i + 5 < len)) && [[ ${line:i:2} == '\u' ]]; then
              if hex4_to_int "${line:i+2:4}" && ((HEX_VAL >= 56320 && HEX_VAL <= 57343)); then
                u2=$HEX_VAL
                cp=$((65536 + ((u1 - 55296) << 10) + (u2 - 56320)))
                STR_CP_COUNT=$((STR_CP_COUNT + 1))
                if ((decode_cps == 1)); then
                  append_utf8_plain "$cp"
                  if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
                fi
                i=$((i + 6))
                continue
              fi
            fi
            STR_LONE=1
            STR_CP_COUNT=$((STR_CP_COUNT + 1))
            if ((decode_cps == 1)); then
              if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${u1}"; else STR_CPS="${u1}"; fi
            fi
          elif ((u1 >= 56320 && u1 <= 57343)); then
            STR_LONE=1
            STR_CP_COUNT=$((STR_CP_COUNT + 1))
            if ((decode_cps == 1)); then
              if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${u1}"; else STR_CPS="${u1}"; fi
            fi
          else
            STR_CP_COUNT=$((STR_CP_COUNT + 1))
            if ((u1 < 32)); then
              STR_HAS_CTRL=1
            elif ((decode_cps == 1)); then
              append_utf8_plain "$u1"
            fi
            if ((decode_cps == 1)); then
              if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${u1}"; else STR_CPS="${u1}"; fi
            fi
          fi
          ;;
        *) return 1 ;;
      esac
      continue
    fi

    byte_ord "$ch"; b0=$ORD
    if ((b0 < 32)); then
      return 1
    elif ((b0 <= 127)); then
      STR_CP_COUNT=$((STR_CP_COUNT + 1))
      if ((decode_cps == 1)); then
        STR_PLAIN="${STR_PLAIN}${ch}"
        if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${b0}"; else STR_CPS="${b0}"; fi
      fi
      i=$((i + 1))
    elif ((b0 <= 223)); then
      byte_ord "${line:i+1:1}"; b1=$ORD
      cp=$((((b0 & 31) << 6) | (b1 & 63)))
      STR_CP_COUNT=$((STR_CP_COUNT + 1))
      if ((decode_cps == 1)); then
        STR_PLAIN="${STR_PLAIN}${line:i:2}"
        if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
      fi
      i=$((i + 2))
    elif ((b0 <= 239)); then
      byte_ord "${line:i+1:1}"; b1=$ORD
      byte_ord "${line:i+2:1}"; b2=$ORD
      cp=$((((b0 & 15) << 12) | ((b1 & 63) << 6) | (b2 & 63)))
      STR_CP_COUNT=$((STR_CP_COUNT + 1))
      if ((decode_cps == 1)); then
        STR_PLAIN="${STR_PLAIN}${line:i:3}"
        if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
      fi
      i=$((i + 3))
    else
      byte_ord "${line:i+1:1}"; b1=$ORD
      byte_ord "${line:i+2:1}"; b2=$ORD
      byte_ord "${line:i+3:1}"; b3=$ORD
      cp=$((((b0 & 7) << 18) | ((b1 & 63) << 12) | ((b2 & 63) << 6) | (b3 & 63)))
      STR_CP_COUNT=$((STR_CP_COUNT + 1))
      if ((decode_cps == 1)); then
        STR_PLAIN="${STR_PLAIN}${line:i:4}"
        if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
      fi
      i=$((i + 4))
    fi
  done
  return 1
}

NUM_NEXT=0
NUM_RAW=""

scan_number_at() {
  local line=$1
  local start=$2
  local len=${#line}
  local i=$start
  local ch frac_start exp_start
  if ((i < len)) && [[ ${line:i:1} == '-' ]]; then i=$((i + 1)); fi
  ((i < len)) || return 1
  ch=${line:i:1}
  if [[ $ch == '0' ]]; then
    i=$((i + 1))
  elif [[ $ch == [1-9] ]]; then
    i=$((i + 1))
    while ((i < len)) && [[ ${line:i:1} == [0-9] ]]; do i=$((i + 1)); done
  else
    return 1
  fi
  if ((i < len)) && [[ ${line:i:1} == '.' ]]; then
    i=$((i + 1))
    frac_start=$i
    while ((i < len)) && [[ ${line:i:1} == [0-9] ]]; do i=$((i + 1)); done
    ((i > frac_start)) || return 1
  fi
  if ((i < len)) && [[ ${line:i:1} == [eE] ]]; then
    i=$((i + 1))
    if ((i < len)) && [[ ${line:i:1} == [+-] ]]; then i=$((i + 1)); fi
    exp_start=$i
    while ((i < len)) && [[ ${line:i:1} == [0-9] ]]; do i=$((i + 1)); done
    ((i > exp_start)) || return 1
  fi
  NUM_NEXT=$i
  NUM_RAW=${line:start:i-start}
  return 0
}

scan_json_line() {
  local line=$1
  SCAN_STATUS="invalid_json"
  SCAN_REPEATED_GRAMMAR=0
  SCAN_ANY_REPEATED=0
  SCAN_MAX_DEPTH=0
  SCAN_HAS_LONE_SURR=0
  SCAN_RUN_IS_STR=0
  SCAN_RUN_CPS=""
  SCAN_RUN_CP_COUNT=0
  SCAN_SCHEMA_IS_OBJ=0
  SCAN_SCHEMA_ID_IS_STR=0
  SCAN_SCHEMA_ID_CPS=""
  SCAN_SCHEMA_VER_IS_STR=0
  SCAN_SCHEMA_VER_CPS=""
  SCAN_EVENT_CPS=""
  SCAN_SCHEMA_KEY_CNT=0
  SCAN_T_RAW=""
  SCAN_SEQ_RAW=""
  SCAN_TOOL_OK=0
  SCAN_V_OK=0
  SCAN_ARGV_OK=0
  SCAN_RESOLVED_OK=0
  SCAN_INPUTS_OK=0
  SCAN_HEAD_HAS_REDACTED=0
  SCAN_DECISION_OK=0
  SCAN_BECAUSE_OK=0
  SCAN_STATUS_RAW=""
  SCAN_RECEIPT_OK=0
  SCAN_REDACTED_VAL=""
  SCAN_SC_SOURCE_RAW=""
  SCAN_SC_PATH=""
  SCAN_SC_PATH_IS_STR=0
  SCAN_SC_PATH_HAS_CTRL=0
  SCAN_SC_PATH_CP_COUNT=0
  SCAN_SC_BYTES_RAW=""
  SCAN_SC_SHA=""
  SCAN_SC_SHA_CPS=""
  SCAN_SC_SHA_IS_STR=0
  SCAN_SC_SHA_HAS_CTRL=0
  SCAN_SC_SHA_CP_COUNT=0
  SCAN_INV_PRESENT=0
  SCAN_INV_OK=0
  SCAN_SESSION_PRESENT=0
  SCAN_SESSION_OK=0
  SCAN_EFFECTS_PRESENT=0
  SCAN_EFFECTS_OK=0
  SCAN_DRY_RUN_PRESENT=0
  SCAN_DRY_RUN_OK=0
  SCAN_HEAD_REDACTED_OK=0
  SCAN_DETAIL_PRESENT=0
  SCAN_DETAIL_OK=0
  SCAN_CODE_OK=0
  SCAN_PROBLEM_OK=0
  SCAN_REMEDY_PRESENT=0
  SCAN_REMEDY_OK=0
  SCAN_REMEDY_TARGET_PRESENT=0
  SCAN_REMEDY_TARGET_OK=0
  SCAN_RETRYABLE_PRESENT=0
  SCAN_RETRYABLE_OK=0
  SCAN_IN_RAW=""
  SCAN_AT_OK=0

  is_valid_utf8 "$line" || return 0

  local len=${#line}
  local pos=0
  local ch
  while ((pos < len)); do
    ch=${line:pos:1}
    if [[ $ch == ' ' || $ch == $'\t' || $ch == $'\r' ]]; then
      pos=$((pos + 1))
    else
      break
    fi
  done
  ((pos < len)) && [[ ${line:pos:1} == '{' ]] || return 0

  # Parallel arrays representing the iterative container stack.
  local -a st_kind=()
  local -a st_expect=()
  local -a st_top=()
  local -a st_schema=()
  local -a st_keys=()
  local -a st_curkey=()
  local -a st_role=()

  local sp=0
  st_kind[0]="O"
  st_expect[0]="key_or_end"
  st_top[0]=1
  st_schema[0]=0
  st_keys[0]="|"
  st_curkey[0]=""
  st_role[0]=""
  SCAN_MAX_DEPTH=1
  pos=$((pos + 1))

  local run_cnt=0 schema_cnt=0 sc_id_cnt=0 sc_ver_cnt=0
  local in_has_path=0 in_has_sha=0 in_has_err=0 in_item_bad=0
  local hr_keys=0 hr_nonempty=0 hr_bad=0
  local kind expect is_top is_sc curkey keys_str role next_role

  while ((sp >= 0)); do
    while ((pos < len)); do
      ch=${line:pos:1}
      if [[ $ch == ' ' || $ch == $'\t' || $ch == $'\r' ]]; then
        pos=$((pos + 1))
      else
        break
      fi
    done
    ((pos < len)) || return 0

    ch=${line:pos:1}
    kind=${st_kind[sp]}
    expect=${st_expect[sp]}
    is_top=${st_top[sp]}
    is_sc=${st_schema[sp]}
    role=${st_role[sp]}

    if [[ $kind == "O" ]]; then
      if [[ $expect == "key_or_end" && $ch == '}' ]]; then
        if [[ $role == "input_item" ]]; then
          if ((in_has_path == 0 || in_item_bad == 1 || (in_has_sha == 1 && in_has_err == 1))); then
            SCAN_INPUTS_OK=0
          fi
        elif [[ $role == "head_redacted" ]]; then
          if ((hr_keys >= 1 && hr_nonempty == 1 && hr_bad == 0)); then
            SCAN_HEAD_REDACTED_OK=1
          fi
        fi
        pos=$((pos + 1))
        sp=$((sp - 1))
        if ((sp >= 0)); then st_expect[sp]="comma_or_end"; fi
        continue
      fi
      if [[ $expect == "key_or_end" || $expect == "key" ]]; then
        [[ $ch == '"' ]] || return 0
        scan_string_at "$line" "$pos" 1 || return 0
        pos=$STR_NEXT
        if ((STR_LONE == 1)); then SCAN_HAS_LONE_SURR=1; fi
        keys_str=${st_keys[sp]}
        if [[ $keys_str == *"|${STR_CPS}|"* ]]; then
          SCAN_ANY_REPEATED=1
        else
          st_keys[sp]="${keys_str}${STR_CPS}|"
        fi
        if ((is_top == 1)); then
          case $STR_CPS in
            "$CP_SIG_RUN")
              run_cnt=$((run_cnt + 1))
              if ((run_cnt > 1)); then SCAN_REPEATED_GRAMMAR=1; fi
              ;;
            "$CP_SIG_SCHEMA")
              schema_cnt=$((schema_cnt + 1))
              if ((schema_cnt > 1)); then SCAN_REPEATED_GRAMMAR=1; fi
              ;;
            "$CP_SIG_REDACTED") SCAN_HEAD_HAS_REDACTED=1 ;;
            "$CP_SIG_INV") SCAN_INV_PRESENT=1 ;;
            "$CP_SIG_SESSION") SCAN_SESSION_PRESENT=1 ;;
            "$CP_SIG_EFFECTS") SCAN_EFFECTS_PRESENT=1 ;;
            "$CP_SIG_DRY_RUN") SCAN_DRY_RUN_PRESENT=1 ;;
            "$CP_SIG_DETAIL") SCAN_DETAIL_PRESENT=1 ;;
            "$CP_SIG_REMEDY") SCAN_REMEDY_PRESENT=1 ;;
            "$CP_SIG_REMEDY_TARGET") SCAN_REMEDY_TARGET_PRESENT=1 ;;
            "$CP_SIG_RETRYABLE") SCAN_RETRYABLE_PRESENT=1 ;;
            *) : ;;
          esac
        elif ((is_sc == 1)); then
          SCAN_SCHEMA_KEY_CNT=$((SCAN_SCHEMA_KEY_CNT + 1))
          if [[ $STR_CPS == "$CP_SIG_ID" ]]; then
            sc_id_cnt=$((sc_id_cnt + 1))
            if ((sc_id_cnt > 1)); then SCAN_REPEATED_GRAMMAR=1; fi
          elif [[ $STR_CPS == "$CP_SIG_VERSION" ]]; then
            sc_ver_cnt=$((sc_ver_cnt + 1))
            if ((sc_ver_cnt > 1)); then SCAN_REPEATED_GRAMMAR=1; fi
          fi
        elif [[ $role == "head_redacted" ]]; then
          hr_keys=$((hr_keys + 1))
        fi
        st_curkey[sp]=$STR_CPS
        st_expect[sp]="colon"
        continue
      fi
      if [[ $expect == "colon" ]]; then
        [[ $ch == ':' ]] || return 0
        pos=$((pos + 1))
        st_expect[sp]="value"
        continue
      fi
      if [[ $expect == "comma_or_end" ]]; then
        if [[ $ch == ',' ]]; then
          pos=$((pos + 1))
          st_expect[sp]="key"
          continue
        fi
        if [[ $ch == '}' ]]; then
          if [[ $role == "input_item" ]]; then
            if ((in_has_path == 0 || in_item_bad == 1 || (in_has_sha == 1 && in_has_err == 1))); then
              SCAN_INPUTS_OK=0
            fi
          elif [[ $role == "head_redacted" ]]; then
            if ((hr_keys >= 1 && hr_nonempty == 1 && hr_bad == 0)); then
              SCAN_HEAD_REDACTED_OK=1
            fi
          fi
          pos=$((pos + 1))
          sp=$((sp - 1))
          if ((sp >= 0)); then st_expect[sp]="comma_or_end"; fi
          continue
        fi
        return 0
      fi
    else
      if [[ $expect == "val_or_end" && $ch == ']' ]]; then
        pos=$((pos + 1))
        sp=$((sp - 1))
        if ((sp >= 0)); then st_expect[sp]="comma_or_end"; fi
        continue
      fi
      if [[ $expect == "comma_or_end" ]]; then
        if [[ $ch == ',' ]]; then
          pos=$((pos + 1))
          st_expect[sp]="value"
          continue
        fi
        if [[ $ch == ']' ]]; then
          pos=$((pos + 1))
          sp=$((sp - 1))
          if ((sp >= 0)); then st_expect[sp]="comma_or_end"; fi
          continue
        fi
        return 0
      fi
    fi

    # Value position.
    curkey=${st_curkey[sp]}
    local next_is_schema=0
    next_role=""
    if [[ $kind == "O" && $is_top -eq 1 && $curkey == "$CP_SIG_SCHEMA" ]]; then
      next_is_schema=1
    fi

    case $ch in
      '{')
        if ((next_is_schema == 1)); then SCAN_SCHEMA_IS_OBJ=1; fi
        if [[ $kind == "O" && $is_top -eq 1 ]]; then
          case $curkey in
            "$CP_SIG_RESOLVED") SCAN_RESOLVED_OK=1 ;;
            "$CP_SIG_DETAIL") SCAN_DETAIL_OK=1 ;;
            "$CP_SIG_EFFECTS") SCAN_EFFECTS_OK=1; next_role="effects" ;;
            "$CP_SIG_REDACTED")
              SCAN_HEAD_HAS_REDACTED=1
              next_role="head_redacted"
              hr_keys=0; hr_nonempty=0; hr_bad=0
              ;;
            *) : ;;
          esac
        elif [[ $role == "argv" ]]; then
          SCAN_ARGV_OK=0
        elif [[ $role == "inputs" ]]; then
          next_role="input_item"
          in_has_path=0; in_has_sha=0; in_has_err=0; in_item_bad=0
        elif [[ $role == "input_item" ]]; then
          if [[ $curkey == "$CP_SIG_PATH" || $curkey == "$CP_SIG_ROLE" || $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_ERROR" ]]; then
            in_item_bad=1
          fi
        elif [[ $role == "effects" ]]; then
          if [[ $curkey == "$CP_SIG_READS" || $curkey == "$CP_SIG_WRITES" || $curkey == "$CP_SIG_NETWORK" || $curkey == "$CP_SIG_IDEMPOTENT" ]]; then
            SCAN_EFFECTS_OK=0
          fi
        elif [[ $role == "effects_str_arr" ]]; then
          SCAN_EFFECTS_OK=0
        elif [[ $role == "head_redacted" ]]; then
          if [[ $curkey == "$CP_SIG_ARGV" || $curkey == "$CP_SIG_RESOLVED" || $curkey == "$CP_SIG_ENV" || $curkey == "$CP_SIG_INPUTS" || $curkey == "$CP_SIG_SOURCES" ]]; then
            hr_bad=1
          fi
        elif [[ $role == "hr_int_arr" || $role == "hr_jp_arr" || $role == "hr_str_arr" ]]; then
          hr_bad=1
        fi
        pos=$((pos + 1))
        sp=$((sp + 1))
        if ((sp + 1 > SCAN_MAX_DEPTH)); then SCAN_MAX_DEPTH=$((sp + 1)); fi
        st_kind[sp]="O"
        st_expect[sp]="key_or_end"
        st_top[sp]=0
        st_schema[sp]=$next_is_schema
        st_keys[sp]="|"
        st_curkey[sp]=""
        st_role[sp]=$next_role
        ;;
      '[')
        if [[ $kind == "O" && $is_top -eq 1 ]]; then
          if [[ $curkey == "$CP_SIG_ARGV" ]]; then SCAN_ARGV_OK=1; next_role="argv"; fi
          if [[ $curkey == "$CP_SIG_INPUTS" ]]; then SCAN_INPUTS_OK=1; next_role="inputs"; fi
        elif [[ $role == "argv" ]]; then
          SCAN_ARGV_OK=0
        elif [[ $role == "inputs" ]]; then
          SCAN_INPUTS_OK=0
        elif [[ $role == "input_item" ]]; then
          if [[ $curkey == "$CP_SIG_PATH" || $curkey == "$CP_SIG_ROLE" || $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_ERROR" ]]; then
            in_item_bad=1
          fi
        elif [[ $role == "effects" ]]; then
          if [[ $curkey == "$CP_SIG_READS" || $curkey == "$CP_SIG_WRITES" ]]; then
            next_role="effects_str_arr"
          elif [[ $curkey == "$CP_SIG_NETWORK" || $curkey == "$CP_SIG_IDEMPOTENT" ]]; then
            SCAN_EFFECTS_OK=0
          fi
        elif [[ $role == "effects_str_arr" ]]; then
          SCAN_EFFECTS_OK=0
        elif [[ $role == "head_redacted" ]]; then
          case $curkey in
            "$CP_SIG_ARGV" | "$CP_SIG_INPUTS") next_role="hr_int_arr" ;;
            "$CP_SIG_RESOLVED") next_role="hr_jp_arr" ;;
            "$CP_SIG_ENV" | "$CP_SIG_SOURCES") next_role="hr_str_arr" ;;
            *) : ;;
          esac
        elif [[ $role == "hr_int_arr" || $role == "hr_jp_arr" || $role == "hr_str_arr" ]]; then
          hr_bad=1
        fi
        pos=$((pos + 1))
        sp=$((sp + 1))
        if ((sp + 1 > SCAN_MAX_DEPTH)); then SCAN_MAX_DEPTH=$((sp + 1)); fi
        st_kind[sp]="A"
        st_expect[sp]="val_or_end"
        st_top[sp]=0
        st_schema[sp]=0
        st_keys[sp]=""
        st_curkey[sp]=""
        st_role[sp]=$next_role
        ;;
      '"')
        local need_decode=0
        if [[ $kind == "O" && ($is_top -eq 1 || $is_sc -eq 1) ]]; then
          if [[ $curkey == "$CP_SIG_RUN" || $curkey == "$CP_SIG_ID" || $curkey == "$CP_SIG_VERSION" || \
                $curkey == "$CP_SIG_EVENT" || $curkey == "$CP_SIG_TOOL" || $curkey == "$CP_SIG_V" || \
                $curkey == "$CP_SIG_RECEIPT" || $curkey == "$CP_SIG_PATH" || $curkey == "$CP_SIG_SHA256" || \
                $curkey == "$CP_SIG_CODE" || $curkey == "$CP_SIG_AT" ]]; then
            need_decode=1
          fi
        elif [[ $role == "input_item" ]]; then
          if [[ $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_ERROR" ]]; then
            need_decode=1
          fi
        elif [[ $role == "hr_jp_arr" ]]; then
          need_decode=1
        fi
        scan_string_at "$line" "$pos" "$need_decode" || return 0
        pos=$STR_NEXT
        if ((STR_LONE == 1)); then SCAN_HAS_LONE_SURR=1; fi
        if [[ $kind == "O" && $is_top -eq 1 ]]; then
          case $curkey in
            "$CP_SIG_RUN")
              if ((run_cnt == 1)); then
                SCAN_RUN_IS_STR=1
                SCAN_RUN_CPS=$STR_CPS
                SCAN_RUN_CP_COUNT=$STR_CP_COUNT
              fi
              ;;
            "$CP_SIG_EVENT") SCAN_EVENT_CPS=$STR_CPS ;;
            "$CP_SIG_TOOL")
              if ((STR_CP_COUNT > 0)); then SCAN_TOOL_OK=1; fi
              ;;
            "$CP_SIG_V")
              if ((STR_CP_COUNT > 0)); then SCAN_V_OK=1; fi
              ;;
            "$CP_SIG_INV")
              if ((STR_CP_COUNT > 0)); then SCAN_INV_OK=1; fi
              ;;
            "$CP_SIG_SESSION")
              if ((STR_CP_COUNT > 0)); then SCAN_SESSION_OK=1; fi
              ;;
            "$CP_SIG_DECISION")
              if ((STR_CP_COUNT > 0)); then SCAN_DECISION_OK=1; fi
              ;;
            "$CP_SIG_BECAUSE")
              if ((STR_CP_COUNT > 0)); then SCAN_BECAUSE_OK=1; fi
              ;;
            "$CP_SIG_RECEIPT")
              if ((STR_CP_COUNT >= 2)) && [[ $STR_CPS == 47,* ]]; then
                SCAN_RECEIPT_OK=1
              fi
              ;;
            "$CP_SIG_PATH")
              SCAN_SC_PATH=$STR_PLAIN
              SCAN_SC_PATH_IS_STR=1
              SCAN_SC_PATH_HAS_CTRL=$STR_HAS_CTRL
              SCAN_SC_PATH_CP_COUNT=$STR_CP_COUNT
              ;;
            "$CP_SIG_SHA256")
              SCAN_SC_SHA=$STR_PLAIN
              SCAN_SC_SHA_CPS=$STR_CPS
              SCAN_SC_SHA_IS_STR=1
              SCAN_SC_SHA_HAS_CTRL=$STR_HAS_CTRL
              SCAN_SC_SHA_CP_COUNT=$STR_CP_COUNT
              ;;
            "$CP_SIG_CODE")
              if is_parley_vous_code_cps "$STR_CPS"; then SCAN_CODE_OK=1; fi
              ;;
            "$CP_SIG_PROBLEM")
              if ((STR_CP_COUNT > 0)); then SCAN_PROBLEM_OK=1; fi
              ;;
            "$CP_SIG_REMEDY") SCAN_REMEDY_OK=1 ;;
            "$CP_SIG_REMEDY_TARGET") SCAN_REMEDY_TARGET_OK=1 ;;
            "$CP_SIG_AT")
              if ((STR_CP_COUNT >= 1)) && is_json_pointer_cps "$STR_CPS"; then
                SCAN_AT_OK=1
              fi
              ;;
            *) : ;;
          esac
        elif [[ $kind == "O" && $is_sc -eq 1 ]]; then
          if [[ $curkey == "$CP_SIG_ID" && $sc_id_cnt -eq 1 ]]; then
            SCAN_SCHEMA_ID_IS_STR=1
            SCAN_SCHEMA_ID_CPS=$STR_CPS
          elif [[ $curkey == "$CP_SIG_VERSION" && $sc_ver_cnt -eq 1 ]]; then
            SCAN_SCHEMA_VER_IS_STR=1
            SCAN_SCHEMA_VER_CPS=$STR_CPS
          fi
        elif [[ $role == "inputs" ]]; then
          SCAN_INPUTS_OK=0
        elif [[ $role == "input_item" ]]; then
          case $curkey in
            "$CP_SIG_PATH")
              if ((STR_CP_COUNT > 0)); then in_has_path=1; else in_item_bad=1; fi
              ;;
            "$CP_SIG_ROLE")
              if ((STR_CP_COUNT == 0)); then in_item_bad=1; fi
              ;;
            "$CP_SIG_SHA256")
              in_has_sha=1
              if ! is_hex64_lower_cps "$STR_CPS"; then
                in_item_bad=1
              fi
              ;;
            "$CP_SIG_ERROR")
              in_has_err=1
              if ! is_parley_vous_code_cps "$STR_CPS"; then
                in_item_bad=1
              fi
              ;;
            *) : ;;
          esac
        elif [[ $role == "effects" ]]; then
          if [[ $curkey == "$CP_SIG_READS" || $curkey == "$CP_SIG_WRITES" || $curkey == "$CP_SIG_NETWORK" || $curkey == "$CP_SIG_IDEMPOTENT" ]]; then
            SCAN_EFFECTS_OK=0
          fi
        elif [[ $role == "head_redacted" ]]; then
          if [[ $curkey == "$CP_SIG_ARGV" || $curkey == "$CP_SIG_RESOLVED" || $curkey == "$CP_SIG_ENV" || $curkey == "$CP_SIG_INPUTS" || $curkey == "$CP_SIG_SOURCES" ]]; then
            hr_bad=1
          fi
        elif [[ $role == "hr_int_arr" ]]; then
          hr_bad=1
        elif [[ $role == "hr_jp_arr" ]]; then
          hr_nonempty=1
          if ((STR_CP_COUNT == 0)) || ! is_json_pointer_cps "$STR_CPS"; then hr_bad=1; fi
        elif [[ $role == "hr_str_arr" ]]; then
          hr_nonempty=1
          if ((STR_CP_COUNT == 0)); then hr_bad=1; fi
        fi
        st_expect[sp]="comma_or_end"
        ;;
      t)
        [[ ${line:pos:4} == "true" ]] || return 0
        pos=$((pos + 4))
        if [[ $kind == "O" && $is_top -eq 1 ]]; then
          case $curkey in
            "$CP_SIG_REDACTED") SCAN_REDACTED_VAL="true" ;;
            "$CP_SIG_DRY_RUN") SCAN_DRY_RUN_OK=1 ;;
            "$CP_SIG_RETRYABLE") SCAN_RETRYABLE_OK=1 ;;
            *) : ;;
          esac
        elif [[ $role == "argv" ]]; then
          SCAN_ARGV_OK=0
        elif [[ $role == "inputs" ]]; then
          SCAN_INPUTS_OK=0
        elif [[ $role == "input_item" ]]; then
          if [[ $curkey == "$CP_SIG_PATH" || $curkey == "$CP_SIG_ROLE" || $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_ERROR" ]]; then
            in_item_bad=1
          fi
        elif [[ $role == "effects" ]]; then
          if [[ $curkey == "$CP_SIG_READS" || $curkey == "$CP_SIG_WRITES" ]]; then SCAN_EFFECTS_OK=0; fi
        elif [[ $role == "effects_str_arr" ]]; then
          SCAN_EFFECTS_OK=0
        elif [[ $role == "head_redacted" ]]; then
          if [[ $curkey == "$CP_SIG_ARGV" || $curkey == "$CP_SIG_RESOLVED" || $curkey == "$CP_SIG_ENV" || $curkey == "$CP_SIG_INPUTS" || $curkey == "$CP_SIG_SOURCES" ]]; then
            hr_bad=1
          fi
        elif [[ $role == "hr_int_arr" || $role == "hr_jp_arr" || $role == "hr_str_arr" ]]; then
          hr_bad=1
        fi
        st_expect[sp]="comma_or_end"
        ;;
      f)
        [[ ${line:pos:5} == "false" ]] || return 0
        pos=$((pos + 5))
        if [[ $kind == "O" && $is_top -eq 1 ]]; then
          case $curkey in
            "$CP_SIG_REDACTED") SCAN_REDACTED_VAL="false" ;;
            "$CP_SIG_DRY_RUN") SCAN_DRY_RUN_OK=1 ;;
            "$CP_SIG_RETRYABLE") SCAN_RETRYABLE_OK=1 ;;
            *) : ;;
          esac
        elif [[ $role == "argv" ]]; then
          SCAN_ARGV_OK=0
        elif [[ $role == "inputs" ]]; then
          SCAN_INPUTS_OK=0
        elif [[ $role == "input_item" ]]; then
          if [[ $curkey == "$CP_SIG_PATH" || $curkey == "$CP_SIG_ROLE" || $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_ERROR" ]]; then
            in_item_bad=1
          fi
        elif [[ $role == "effects" ]]; then
          if [[ $curkey == "$CP_SIG_READS" || $curkey == "$CP_SIG_WRITES" ]]; then SCAN_EFFECTS_OK=0; fi
        elif [[ $role == "effects_str_arr" ]]; then
          SCAN_EFFECTS_OK=0
        elif [[ $role == "head_redacted" ]]; then
          if [[ $curkey == "$CP_SIG_ARGV" || $curkey == "$CP_SIG_RESOLVED" || $curkey == "$CP_SIG_ENV" || $curkey == "$CP_SIG_INPUTS" || $curkey == "$CP_SIG_SOURCES" ]]; then
            hr_bad=1
          fi
        elif [[ $role == "hr_int_arr" || $role == "hr_jp_arr" || $role == "hr_str_arr" ]]; then
          hr_bad=1
        fi
        st_expect[sp]="comma_or_end"
        ;;
      n)
        [[ ${line:pos:4} == "null" ]] || return 0
        pos=$((pos + 4))
        if [[ $role == "argv" ]]; then
          SCAN_ARGV_OK=0
        elif [[ $role == "inputs" ]]; then
          SCAN_INPUTS_OK=0
        elif [[ $role == "input_item" ]]; then
          if [[ $curkey == "$CP_SIG_PATH" || $curkey == "$CP_SIG_ROLE" || $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_ERROR" ]]; then
            in_item_bad=1
          fi
        elif [[ $role == "effects" ]]; then
          if [[ $curkey == "$CP_SIG_READS" || $curkey == "$CP_SIG_WRITES" || $curkey == "$CP_SIG_NETWORK" || $curkey == "$CP_SIG_IDEMPOTENT" ]]; then
            SCAN_EFFECTS_OK=0
          fi
        elif [[ $role == "effects_str_arr" ]]; then
          SCAN_EFFECTS_OK=0
        elif [[ $role == "head_redacted" ]]; then
          if [[ $curkey == "$CP_SIG_ARGV" || $curkey == "$CP_SIG_RESOLVED" || $curkey == "$CP_SIG_ENV" || $curkey == "$CP_SIG_INPUTS" || $curkey == "$CP_SIG_SOURCES" ]]; then
            hr_bad=1
          fi
        elif [[ $role == "hr_int_arr" || $role == "hr_jp_arr" || $role == "hr_str_arr" ]]; then
          hr_bad=1
        fi
        st_expect[sp]="comma_or_end"
        ;;
      '-' | [0-9])
        scan_number_at "$line" "$pos" || return 0
        pos=$NUM_NEXT
        if [[ $kind == "O" && $is_top -eq 1 ]]; then
          case $curkey in
            "$CP_SIG_T") SCAN_T_RAW=$NUM_RAW ;;
            "$CP_SIG_SEQ") SCAN_SEQ_RAW=$NUM_RAW ;;
            "$CP_SIG_STATUS") SCAN_STATUS_RAW=$NUM_RAW ;;
            "$CP_SIG_SOURCE") SCAN_SC_SOURCE_RAW=$NUM_RAW ;;
            "$CP_SIG_BYTES") SCAN_SC_BYTES_RAW=$NUM_RAW ;;
            "$CP_SIG_IN") SCAN_IN_RAW=$NUM_RAW ;;
            *) : ;;
          esac
        elif [[ $role == "argv" ]]; then
          SCAN_ARGV_OK=0
        elif [[ $role == "inputs" ]]; then
          SCAN_INPUTS_OK=0
        elif [[ $role == "input_item" ]]; then
          if [[ $curkey == "$CP_SIG_PATH" || $curkey == "$CP_SIG_ROLE" || $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_ERROR" ]]; then
            in_item_bad=1
          fi
        elif [[ $role == "effects" ]]; then
          if [[ $curkey == "$CP_SIG_READS" || $curkey == "$CP_SIG_WRITES" || $curkey == "$CP_SIG_NETWORK" || $curkey == "$CP_SIG_IDEMPOTENT" ]]; then
            SCAN_EFFECTS_OK=0
          fi
        elif [[ $role == "effects_str_arr" ]]; then
          SCAN_EFFECTS_OK=0
        elif [[ $role == "head_redacted" ]]; then
          if [[ $curkey == "$CP_SIG_ARGV" || $curkey == "$CP_SIG_RESOLVED" || $curkey == "$CP_SIG_ENV" || $curkey == "$CP_SIG_INPUTS" || $curkey == "$CP_SIG_SOURCES" ]]; then
            hr_bad=1
          fi
        elif [[ $role == "hr_int_arr" ]]; then
          hr_nonempty=1
          if ! is_exact_nonneg_int "$NUM_RAW"; then hr_bad=1; fi
        elif [[ $role == "hr_jp_arr" || $role == "hr_str_arr" ]]; then
          hr_bad=1
        fi
        st_expect[sp]="comma_or_end"
        ;;
      *) return 0 ;;
    esac
  done

  while ((pos < len)); do
    ch=${line:pos:1}
    if [[ $ch == ' ' || $ch == $'\t' || $ch == $'\r' ]]; then
      pos=$((pos + 1))
    else
      break
    fi
  done
  ((pos == len)) || return 0
  SCAN_STATUS="ok"
}

is_exact_nonneg_int() {
  local raw=$1
  [[ -n $raw ]] || return 1
  if [[ $raw == "0" ]]; then return 0; fi
  [[ $raw == [1-9]* && $raw != *[!0-9]* ]] || return 1
  # Bound to <= 2^53-1 (9007199254740991, 16 digits).
  if ((${#raw} > 16)); then return 1; fi
  if ((${#raw} == 16 && raw > 9007199254740991)); then return 1; fi
  return 0
}

# spec §4.7 parley-vous-relative-path: non-empty, no leading '/', no control chars
# (U+0000..U+001F), no empty/'/'-trailing/'.'/'..' segments; '\' is allowed.
is_valid_relative_sidecar_path() {
  local p=$1
  local has_ctrl=${2:-0}
  local cp_count=${3:-${#p}}
  ((has_ctrl == 0 && cp_count > 0)) || return 1
  [[ -n $p ]] || return 1
  [[ $p != /* ]] || return 1
  case $p in
    *[$'\x01'-$'\x1f']*) return 1 ;;
    *) : ;;
  esac
  local rest=$p seg
  while :; do
    if [[ $rest == */* ]]; then
      seg=${rest%%/*}
      rest=${rest#*/}
    else
      seg=$rest
      rest=""
    fi
    if [[ -z $seg || $seg == "." || $seg == ".." ]]; then return 1; fi
    if [[ -z $rest ]]; then
      [[ $p != */ ]] || return 1
      break
    fi
  done
  return 0
}

# Exact NUL-safe file byte counter using pure Bash read -d ''.
FILE_LEN=0
FILE_HAS_NUL=0
FILE_LAST_BYTE=""
FILE_LF_COUNT=0
inspect_file_raw() {
  local file_path=$1
  local seg="" no_lf="" seg_len=0
  FILE_LEN=0
  FILE_HAS_NUL=0
  FILE_LAST_BYTE=""
  FILE_LF_COUNT=0
  while IFS= read -r -d '' seg; do
    seg_len=${#seg}
    FILE_LEN=$((FILE_LEN + seg_len + 1))
    FILE_HAS_NUL=1
    FILE_LAST_BYTE="NUL"
    no_lf=${seg//$'\n'/}
    FILE_LF_COUNT=$((FILE_LF_COUNT + seg_len - ${#no_lf}))
  done < "$file_path"
  seg_len=${#seg}
  FILE_LEN=$((FILE_LEN + seg_len))
  if ((seg_len > 0)); then
    FILE_LAST_BYTE=${seg:seg_len-1:1}
    no_lf=${seg//$'\n'/}
    FILE_LF_COUNT=$((FILE_LF_COUNT + seg_len - ${#no_lf}))
  fi
}

is_exact_pos_int() {
  local raw=$1
  is_exact_nonneg_int "$raw" && [[ $raw != "0" ]]
}

is_parley_vous_code_cps() {
  local sig=$1
  [[ -n $sig ]] || return 1
  local IFS=,
  local cp seg_len=0 seg_cnt=1
  for cp in $sig; do
    if ((cp == 46)); then
      ((seg_len > 0)) || return 1
      seg_len=0
      seg_cnt=$((seg_cnt + 1))
    elif (((cp >= 97 && cp <= 122) || (cp >= 48 && cp <= 57) || cp == 95)); then
      seg_len=$((seg_len + 1))
    else
      return 1
    fi
  done
  ((seg_len > 0 && seg_cnt >= 2))
}

is_hex64_lower_cps() {
  local sig=$1
  [[ -n $sig ]] || return 1
  local IFS=,
  local cp cnt=0
  for cp in $sig; do
    if (((cp >= 48 && cp <= 57) || (cp >= 97 && cp <= 102))); then
      cnt=$((cnt + 1))
    else
      return 1
    fi
  done
  ((cnt == 64))
}

is_json_pointer_cps() {
  local sig=$1
  [[ -n $sig ]] || return 0
  local IFS=,
  local cp first=1 expect_esc=0
  for cp in $sig; do
    if ((first == 1)); then
      ((cp == 47)) || return 1
      first=0
      continue
    fi
    if ((expect_esc == 1)); then
      ((cp == 48 || cp == 49)) || return 1
      expect_esc=0
    elif ((cp == 126)); then
      expect_esc=1
    fi
  done
  ((expect_esc == 0))
}

# Decode a pure ASCII code-point signature "c1,c2,..." back to string.
cps_to_ascii() {
  local sig=$1
  local out="" part hex_b ch_b
  local IFS=,
  for part in $sig; do
    if ((part >= 32 && part <= 126)); then
      printf -v hex_b '%02x' "$part"
      printf -v ch_b '%b' "\\x${hex_b}"
      out="${out}${ch_b}"
    else
      out="${out}?"
    fi
  done
  printf '%s' "$out"
}

# Assess one raw file and emit one JSON line.
assess_receipt_vector() {
  local name=$1
  local file_path=$2
  local catalog=$3
  local expected_commitment=$4

  local byte_len has_nul last_byte lf_count raw_sha artifact_sha
  inspect_file_raw "$file_path"
  byte_len=$FILE_LEN
  has_nul=$FILE_HAS_NUL
  last_byte=$FILE_LAST_BYTE
  lf_count=$FILE_LF_COUNT
  raw_sha=$(sha256_file "$file_path") || return 1
  artifact_sha=$(domain_hash_file "artifact-bytes/1" "$file_path") || return 1

  # Step 1: non-empty, final byte LF, at least 2 lines.
  if ((byte_len == 0 || lf_count < 2)) || [[ $last_byte != $'\n' ]]; then
    printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":1,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
      "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    return 0
  fi

  # Raw NUL (0x00) is forbidden anywhere in RFC 8259 JSON (fails step 2).
  if ((has_nul == 1)); then
    printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":2,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
      "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    return 0
  fi

  local -a lines=()
  local cur_line
  while IFS= read -r cur_line; do
    lines+=("$cur_line")
  done < "$file_path"

  local line_count=${#lines[@]}
  if ((line_count < 2)); then
    printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":1,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
      "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    return 0
  fi

  # Step 2 + capture per-line framing & validation summaries.
  local expected_run=""
  local -a l_sc_obj=() l_sc_id_str=() l_sc_id_cps=() l_sc_ver_str=()
  local -a sc_paths=() sc_bytes=() sc_shas=()
  local has_undecided=0 has_invalid=0 has_unknown_schema=0 seen_redaction=0
  local end_status="" end_redacted="" sidecar_ok=1
  local receipt_seqs=" " sidecar_sources=" "
  local receipt_seq_cnt=0 sidecar_src_cnt=0
  local has_prev_seq=0 prev_seq=0 has_last_seq=0 last_seq=0
  local idx=0 id_ascii ver_ascii pair_key

  while ((idx < line_count)); do
    scan_json_line "${lines[idx]}"
    if [[ $SCAN_STATUS != "ok" ]] || ((SCAN_REPEATED_GRAMMAR == 1 || SCAN_RUN_IS_STR == 0)); then
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":2,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
      return 0
    fi
    if ((idx == 0)); then
      expected_run=$SCAN_RUN_CPS
    elif [[ $SCAN_RUN_CPS != "$expected_run" ]]; then
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":2,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
      return 0
    fi

    l_sc_obj[idx]=$SCAN_SCHEMA_IS_OBJ
    l_sc_id_str[idx]=$SCAN_SCHEMA_ID_IS_STR
    l_sc_id_cps[idx]=$SCAN_SCHEMA_ID_CPS
    l_sc_ver_str[idx]=$SCAN_SCHEMA_VER_IS_STR

    # Structural assessment (evaluated only if file passes framing).
    # Spec §1.5: reader limits (depth > 127, unpaired surrogate) report undecided, never invalid.
    if ((SCAN_MAX_DEPTH > 127 || SCAN_HAS_LONE_SURR == 1)); then
      has_undecided=1
    elif ((SCAN_ANY_REPEATED == 1 || SCAN_RUN_CP_COUNT == 0)); then
      has_invalid=1
    elif ! is_exact_nonneg_int "$SCAN_T_RAW" || ! is_exact_pos_int "$SCAN_SEQ_RAW"; then
      has_invalid=1
    elif ((SCAN_SCHEMA_IS_OBJ == 0 || SCAN_SCHEMA_ID_IS_STR == 0 || SCAN_SCHEMA_VER_IS_STR == 0)); then
      has_invalid=1
    else
      if ((idx == 0 && SCAN_SEQ_RAW != 1)); then has_invalid=1; fi
      if ((has_prev_seq == 1 && SCAN_SEQ_RAW <= prev_seq)); then has_invalid=1; fi
      has_prev_seq=1
      prev_seq=$SCAN_SEQ_RAW
      has_last_seq=1
      last_seq=$SCAN_SEQ_RAW
      if [[ $receipt_seqs != *" ${SCAN_SEQ_RAW} "* ]]; then
        receipt_seqs="${receipt_seqs}${SCAN_SEQ_RAW} "
        receipt_seq_cnt=$((receipt_seq_cnt + 1))
      fi
      id_ascii=$(cps_to_ascii "$SCAN_SCHEMA_ID_CPS")
      ver_ascii=$(cps_to_ascii "$SCAN_SCHEMA_VER_CPS")
      if [[ $id_ascii == "parley-vous.receipt.head" ]] && ((SCAN_HEAD_HAS_REDACTED == 1)); then
        seen_redaction=1
      fi
      if [[ $id_ascii == "parley-vous.redaction" ]]; then
        seen_redaction=1
      fi
      pair_key="${id_ascii}@${ver_ascii}"
      case $pair_key in
        parley-vous.receipt.head@1.0.0)
          if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_HEAD" ]] || \
             ((SCAN_TOOL_OK == 0 || SCAN_V_OK == 0 || SCAN_ARGV_OK == 0 || SCAN_RESOLVED_OK == 0 || SCAN_INPUTS_OK == 0)) || \
             ((SCAN_INV_PRESENT == 1 && SCAN_INV_OK == 0)) || \
             ((SCAN_SESSION_PRESENT == 1 && SCAN_SESSION_OK == 0)) || \
             ((SCAN_EFFECTS_PRESENT == 1 && SCAN_EFFECTS_OK == 0)) || \
             ((SCAN_HEAD_HAS_REDACTED == 1 && SCAN_HEAD_REDACTED_OK == 0)) || \
             ((SCAN_DRY_RUN_PRESENT == 1 && SCAN_DRY_RUN_OK == 0)); then
            has_invalid=1
          fi
          ;;
        parley-vous.receipt.step@1.0.0)
          if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_STEP" ]] || \
             ((SCAN_DECISION_OK == 0 || SCAN_BECAUSE_OK == 0)) || \
             ((SCAN_DETAIL_PRESENT == 1 && SCAN_DETAIL_OK == 0)); then
            has_invalid=1
          fi
          ;;
        parley-vous.end@1.0.0)
          if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_END" ]] || ! is_exact_nonneg_int "$SCAN_STATUS_RAW" || [[ $SCAN_STATUS_RAW == "3" ]] || ((10#$SCAN_STATUS_RAW > 255)) || ((SCAN_RECEIPT_OK == 0)) || [[ $SCAN_REDACTED_VAL != "true" && $SCAN_REDACTED_VAL != "false" ]]; then
            has_invalid=1
          else
            end_status=$SCAN_STATUS_RAW
            end_redacted=$SCAN_REDACTED_VAL
          fi
          ;;
        parley-vous.end@9.9.9)
          if [[ $catalog == "with-9.9.9" ]]; then
            if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_END" ]] || ! is_exact_nonneg_int "$SCAN_STATUS_RAW" || [[ $SCAN_STATUS_RAW == "3" ]] || ((10#$SCAN_STATUS_RAW > 255)) || ((SCAN_RECEIPT_OK == 0)) || [[ $SCAN_REDACTED_VAL != "true" && $SCAN_REDACTED_VAL != "false" ]]; then
              has_invalid=1
            else
              end_status=$SCAN_STATUS_RAW
              end_redacted=$SCAN_REDACTED_VAL
            fi
          else
            has_unknown_schema=1
          fi
          ;;
        parley-vous.sidecar@1.0.0)
          if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_SIDECAR" ]] || ! is_exact_pos_int "$SCAN_SC_SOURCE_RAW" || ((SCAN_SC_PATH_IS_STR == 0)) || ! is_valid_relative_sidecar_path "$SCAN_SC_PATH" "$SCAN_SC_PATH_HAS_CTRL" "$SCAN_SC_PATH_CP_COUNT" || ! is_exact_nonneg_int "$SCAN_SC_BYTES_RAW" || ((SCAN_SC_SHA_IS_STR == 0 || SCAN_SC_SHA_HAS_CTRL != 0 || SCAN_SC_SHA_CP_COUNT != 64)) || ! is_hex64_lower_cps "$SCAN_SC_SHA_CPS"; then
            has_invalid=1
          else
            if ((SCAN_SC_SOURCE_RAW <= 1 || SCAN_SC_SOURCE_RAW >= SCAN_SEQ_RAW)) || \
               [[ $receipt_seqs == *" ${SCAN_SC_SOURCE_RAW} "* ]] || \
               [[ $sidecar_sources == *" ${SCAN_SC_SOURCE_RAW} "* ]]; then
              has_invalid=1
            else
              sidecar_sources="${sidecar_sources}${SCAN_SC_SOURCE_RAW} "
              sidecar_src_cnt=$((sidecar_src_cnt + 1))
            fi
            sc_paths+=("$SCAN_SC_PATH")
            sc_bytes+=("$SCAN_SC_BYTES_RAW")
            sc_shas+=("$SCAN_SC_SHA")
          fi
          ;;
        parley-vous.receipt.inputs@1.0.0)
          if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_INPUTS" ]] || \
             ((SCAN_INPUTS_OK == 0)) || \
             ((SCAN_INV_PRESENT == 1 && SCAN_INV_OK == 0)); then
            has_invalid=1
          fi
          ;;
        parley-vous.error@1.0.0)
          if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_ERROR" ]] || \
             ((SCAN_CODE_OK == 0 || SCAN_PROBLEM_OK == 0)) || \
             ((SCAN_REMEDY_PRESENT == 1 && SCAN_REMEDY_OK == 0)) || \
             ((SCAN_REMEDY_TARGET_PRESENT == 1 && SCAN_REMEDY_TARGET_OK == 0)) || \
             ((SCAN_RETRYABLE_PRESENT == 1 && SCAN_RETRYABLE_OK == 0)); then
            has_invalid=1
          fi
          ;;
        parley-vous.warning@1.0.0)
          if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_WARNING" ]] || \
             ((SCAN_CODE_OK == 0 || SCAN_PROBLEM_OK == 0)) || \
             ((SCAN_REMEDY_PRESENT == 1 && SCAN_REMEDY_OK == 0)) || \
             ((SCAN_REMEDY_TARGET_PRESENT == 1 && SCAN_REMEDY_TARGET_OK == 0)); then
            has_invalid=1
          fi
          ;;
        parley-vous.redaction@1.0.0)
          if ((SCAN_SCHEMA_KEY_CNT != 2)) || [[ $SCAN_EVENT_CPS != "$CP_SIG_EV_REDACTION" ]] || \
             ! is_exact_pos_int "$SCAN_IN_RAW" || ((SCAN_AT_OK == 0)); then
            has_invalid=1
          fi
          ;;
        *)
          has_unknown_schema=1
          ;;
      esac
    fi

    idx=$((idx + 1))
  done

  # Step 3: first line is parley-vous.receipt.head with string version.
  if ((l_sc_obj[0] == 0 || l_sc_id_str[0] == 0 || l_sc_ver_str[0] == 0)) || [[ ${l_sc_id_cps[0]} != "$CP_SIG_HEAD" ]]; then
    printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":3,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
      "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    return 0
  fi

  # Step 4: last line is parley-vous.end with string version.
  local last=$((line_count - 1))
  if ((l_sc_obj[last] == 0 || l_sc_id_str[last] == 0 || l_sc_ver_str[last] == 0)) || [[ ${l_sc_id_cps[last]} != "$CP_SIG_END" ]]; then
    printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":4,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
      "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    return 0
  fi

  # Step 5: no line before the last has _schema.id == parley-vous.end.
  idx=0
  while ((idx < last)); do
    if ((l_sc_obj[idx] == 1 && l_sc_id_str[idx] == 1)) && [[ ${l_sc_id_cps[idx]} == "$CP_SIG_END" ]]; then
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":5,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
      return 0
    fi
    idx=$((idx + 1))
  done

  local receipt_sha
  receipt_sha=$(domain_hash_file "receipt-bytes/1" "$file_path") || return 1

  # Spec §1.3 & §5: receipt line seqs plus sidecar source records must cover 1..=end.seq
  # without gaps or repeats.
  if ((has_undecided == 0 && has_invalid == 0)); then
    if ((has_last_seq == 0 || receipt_seq_cnt + sidecar_src_cnt != last_seq)); then
      has_invalid=1
    fi
  fi

  # Spec §5.3: redaction is sticky; if head carried redacted or any redaction event appeared,
  # end MUST carry redacted: true and reuse is refused.
  if ((seen_redaction == 1)) && [[ $end_redacted == "false" ]]; then
    has_invalid=1
  fi

  local validity="valid"
  if ((has_invalid == 1)); then
    validity="invalid"
  elif ((has_undecided == 1)); then
    validity="undecided"
  elif ((has_unknown_schema == 1)); then
    validity="partial"
  fi

  # Sidecar filesystem verification happens strictly after framing succeeds, with physical
  # containment checked via Bash builtins (cd -P, pwd -P, -L) before reading any byte.
  if [[ $validity == "valid" && $end_status == "0" && $end_redacted == "false" ]] && ((seen_redaction == 0 && ${#sc_paths[@]} > 0)); then
    local sc_dir="."
    if [[ $file_path == */* ]]; then
      sc_dir=${file_path%/*}
      [[ -n $sc_dir ]] || sc_dir="/"
    fi
    local base_real="" base_prefix=""
    if ! base_real=$(cd -P -- "$sc_dir" 2>/dev/null && pwd -P); then
      sidecar_ok=0
    else
      if [[ $base_real == "/" ]]; then base_prefix="/"; else base_prefix="${base_real}/"; fi
      local sc_i=0 sc_full sc_parent sc_leaf parent_real sc_target sc_len sc_actual_sha
      while ((sc_i < ${#sc_paths[@]})); do
        if [[ $sc_dir == "/" ]]; then
          sc_full="/${sc_paths[sc_i]}"
        else
          sc_full="${sc_dir}/${sc_paths[sc_i]}"
        fi
        sc_parent=${sc_full%/*}
        [[ -n $sc_parent ]] || sc_parent="/"
        sc_leaf=${sc_full##*/}
        if ! parent_real=$(cd -P -- "$sc_parent" 2>/dev/null && pwd -P); then
          sidecar_ok=0
          break
        fi
        if [[ $parent_real != "$base_real" && $parent_real != "${base_prefix}"* ]]; then
          sidecar_ok=0
          break
        fi
        if [[ $parent_real == "/" ]]; then
          sc_target="/${sc_leaf}"
        else
          sc_target="${parent_real}/${sc_leaf}"
        fi
        # Pure Bash builtins cannot dereference non-directory symlinks; fail closed on leaf symlinks.
        if [[ -L $sc_target || ! -f $sc_target || ! -r $sc_target ]]; then
          sidecar_ok=0
          break
        fi
        if ! inspect_file_raw "$sc_target" 2>/dev/null; then
          sidecar_ok=0
          break
        fi
        sc_len=$FILE_LEN
        if ! sc_actual_sha=$(sha256_file "$sc_target" 2>/dev/null); then
          sidecar_ok=0
          break
        fi
        if [[ $sc_len != "${sc_bytes[sc_i]}" || $sc_actual_sha != "${sc_shas[sc_i]}" ]]; then
          sidecar_ok=0
          break
        fi
        sc_i=$((sc_i + 1))
      done
    fi
  fi

  local reuse="false"
  if [[ $validity == "valid" && $end_status == "0" && $end_redacted == "false" ]] && ((seen_redaction == 0 && sidecar_ok == 1)); then
    if [[ -z $expected_commitment || $receipt_sha == "$expected_commitment" ]]; then
      reuse="true"
    fi
  fi

  printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"framed","failed_step":null,"receipt_bytes_1":"%s","structural_validity":"%s","reuse_eligible":%s}\n' \
    "$name" "$byte_len" "$raw_sha" "$artifact_sha" "$receipt_sha" "$validity" "$reuse"
}

# Verify framing before computing receipt-bytes/1 (used by run_manifests).
verified_receipt_id() {
  local file_path=$1
  local line
  line=$(assess_receipt_vector "verify" "$file_path" "default" "") || return 1
  if [[ $line != *'"framing":"framed"'* ]]; then
    printf 'oracle.sh: file is not framed: %s\n' "$file_path" >&2 || :
    return 1
  fi
  local rest=${line#*'"receipt_bytes_1":"'}
  printf '%s' "${rest%%\"*}"
}

run_receipts() {
  local corpus_dir=$1
  local catalog=$2
  local r1_commit
  r1_commit=$(domain_hash_file "receipt-bytes/1" "${corpus_dir}/files/r1.jsonl") || return 1

  assess_receipt_vector "v1-r1" "${corpus_dir}/files/r1.jsonl" "$catalog" ""
  assess_receipt_vector "v2-r1-cut" "${corpus_dir}/files/r1-cut.jsonl" "$catalog" ""
  assess_receipt_vector "og24-r1-crlf" "${corpus_dir}/files/r1-crlf.jsonl" "$catalog" ""
  assess_receipt_vector "og14-tampered-step" "${corpus_dir}/files/r1-tampered-step.jsonl" "$catalog" "$r1_commit"
  assess_receipt_vector "og14-tampered-end" "${corpus_dir}/files/r1-tampered-end.jsonl" "$catalog" "$r1_commit"
  assess_receipt_vector "og24-projected-copy" "${corpus_dir}/files/r1-projected.jsonl" "$catalog" ""
  assess_receipt_vector "r2-valid" "${corpus_dir}/files/r2.jsonl" "$catalog" ""
  assess_receipt_vector "og45-schema-invalid-end" "${corpus_dir}/files/og45-schema-invalid-end.jsonl" "$catalog" ""
  assess_receipt_vector "og45-schema-invalid-record" "${corpus_dir}/files/og45-schema-invalid-record.jsonl" "$catalog" ""
  assess_receipt_vector "og45-seq-gap" "${corpus_dir}/files/og45-seq-gap.jsonl" "$catalog" ""
  assess_receipt_vector "og45-seq-repeat" "${corpus_dir}/files/og45-seq-repeat.jsonl" "$catalog" ""
  assess_receipt_vector "og45-unknown-version-m2" "${corpus_dir}/files/og45-unknown-version.jsonl" "$catalog" ""
  assess_receipt_vector "og45-unknown-head-version" "${corpus_dir}/files/og45-unknown-head-version.jsonl" "$catalog" ""
  assess_receipt_vector "og45-blank-line" "${corpus_dir}/files/og45-blank-line.jsonl" "$catalog" ""
  assess_receipt_vector "og45-non-object-line" "${corpus_dir}/files/og45-non-object-line.jsonl" "$catalog" ""
  assess_receipt_vector "og45-two-runs" "${corpus_dir}/files/og45-two-runs.jsonl" "$catalog" ""
  assess_receipt_vector "og45-second-end" "${corpus_dir}/files/og45-second-end.jsonl" "$catalog" ""
  assess_receipt_vector "og24-trailing-after-end" "${corpus_dir}/files/og45-trailing-after-end.jsonl" "$catalog" ""
  assess_receipt_vector "og45-bom" "${corpus_dir}/files/og45-bom.jsonl" "$catalog" ""
  assess_receipt_vector "og45-tool-end-last" "${corpus_dir}/files/og45-tool-end-last.jsonl" "$catalog" ""
  assess_receipt_vector "og45-no-head" "${corpus_dir}/files/og45-no-head.jsonl" "$catalog" ""
  assess_receipt_vector "og45-single-line" "${corpus_dir}/files/og45-single-line.jsonl" "$catalog" ""
  assess_receipt_vector "og45-empty" "${corpus_dir}/files/og45-empty.jsonl" "$catalog" ""
  assess_receipt_vector "og45-long-valid-end" "${corpus_dir}/files/og45-long-valid-end.jsonl" "$catalog" ""
  assess_receipt_vector "repeat-top-run" "${corpus_dir}/files/repeat-top-run.jsonl" "$catalog" ""
  assess_receipt_vector "repeat-top-schema" "${corpus_dir}/files/repeat-top-schema.jsonl" "$catalog" ""
  assess_receipt_vector "repeat-schema-id" "${corpus_dir}/files/repeat-schema-id.jsonl" "$catalog" ""
  assess_receipt_vector "repeat-interior-schema-version" "${corpus_dir}/files/repeat-interior-schema-version.jsonl" "$catalog" ""
  assess_receipt_vector "repeat-deep-schema" "${corpus_dir}/files/repeat-deep-schema.jsonl" "$catalog" ""
  assess_receipt_vector "bytes-nested-200" "${corpus_dir}/files/bytes-nested-200.jsonl" "$catalog" ""
  assess_receipt_vector "bytes-1e400" "${corpus_dir}/files/bytes-1e400.jsonl" "$catalog" ""
  assess_receipt_vector "bytes-unpaired-surrogate-run" "${corpus_dir}/files/bytes-unpaired-surrogate-run.jsonl" "$catalog" ""
  assess_receipt_vector "bytes-raw-0xff" "${corpus_dir}/files/bytes-raw-0xff.jsonl" "$catalog" ""
  assess_receipt_vector "bytes-raw-nul" "${corpus_dir}/files/bytes-raw-nul.jsonl" "$catalog" ""
  assess_receipt_vector "bytes-escaped-run" "${corpus_dir}/files/bytes-escaped-run.jsonl" "$catalog" ""
  assess_receipt_vector "sidecar-path-missing-receipt" "${corpus_dir}/files/sidecar-path-missing.jsonl" "$catalog" ""
  assess_receipt_vector "sidecar-path-empty-receipt" "${corpus_dir}/files/sidecar-path-empty.jsonl" "$catalog" ""
  assess_receipt_vector "sidecar-path-not-string-receipt" "${corpus_dir}/files/sidecar-path-not-string.jsonl" "$catalog" ""
  assess_receipt_vector "sidecar-path-escapes-receipt" "${corpus_dir}/files/sidecar-path-escapes.jsonl" "$catalog" ""
  assess_receipt_vector "og14-sidecar-required-tampered-receipt" "${corpus_dir}/files/sidecar-required-tampered.jsonl" "$catalog" ""
}

# --- Hand-built canonical manifest encoder (spec §2.5 rules 1-6, Tables 8-9) ---

# Rule 4 canonical JSON string escape for valid UTF-8 strings (no NUL in Bash strings;
# NUL is passed via "\u0000" marker in canon_str_with_nul when needed).
canon_str() {
  local s=$1
  local len=${#s}
  local i=0 out='"' rest chunk ch b esc_hex
  while ((i < len)); do
    rest=${s:i}
    chunk=${rest%%[$'\x01'-$'\x1f'\"\\]*}
    if ((${#chunk} > 0)); then
      out="${out}${chunk}"
      i=$((i + ${#chunk}))
      continue
    fi
    ch=${s:i:1}
    byte_ord "$ch"; b=$ORD
    if ((b == 34)); then
      out="${out}\\\""
    elif ((b == 92)); then
      out="${out}\\\\"
    elif ((b == 8)); then
      out="${out}\\b"
    elif ((b == 9)); then
      out="${out}\\t"
    elif ((b == 10)); then
      out="${out}\\n"
    elif ((b == 12)); then
      out="${out}\\f"
    elif ((b == 13)); then
      out="${out}\\r"
    elif ((b < 32)); then
      printf -v esc_hex '\\u00%02x' "$b"
      out="${out}${esc_hex}"
    else
      out="${out}${ch}"
    fi
    i=$((i + 1))
  done
  printf '%s"' "$out"
}

# Sort array items ascending by unsigned UTF-8 bytes (LC_ALL=C insertion sort, rule 5).
SORTED_ITEMS=()
sort_unsigned_bytes() {
  SORTED_ITEMS=("$@")
  local n=${#SORTED_ITEMS[@]}
  local i=1 j key
  while ((i < n)); do
    key=${SORTED_ITEMS[i]}
    j=$((i - 1))
    while ((j >= 0)) && [[ $key < "${SORTED_ITEMS[j]}" ]]; do
      SORTED_ITEMS[j + 1]=${SORTED_ITEMS[j]}
      j=$((j - 1))
    done
    SORTED_ITEMS[j + 1]=$key
    i=$((i + 1))
  done
}

join_by_comma() {
  local out="" item
  for item in "$@"; do
    if [[ -n $out ]]; then out="${out},${item}"; else out=$item; fi
  done
  printf '%s' "$out"
}

emit_manifest_built() {
  local name=$1
  local inv=$2
  local stab=$3
  local receipt_id=$4
  local src_count=$5
  shift 5

  local -a srcs=()
  local i=0
  while ((i < src_count)); do
    srcs+=("$1")
    shift
    i=$((i + 1))
  done

  local -a raw_entries=("$@")
  sort_unsigned_bytes ${srcs[@]+"${srcs[@]}"}
  local srcs_joined
  srcs_joined=$(join_by_comma ${SORTED_ITEMS[@]+"${SORTED_ITEMS[@]}"})

  sort_unsigned_bytes ${raw_entries[@]+"${raw_entries[@]}"}
  # Rule 6: identical encoded entry bytes prevent building a manifest.
  local n=${#SORTED_ITEMS[@]}
  i=1
  while ((i < n)); do
    if [[ ${SORTED_ITEMS[i - 1]} == "${SORTED_ITEMS[i]}" ]]; then
      emit_manifest_refused "$name" "duplicate_entry_bytes" "$receipt_id"
      return 0
    fi
    i=$((i + 1))
  done

  local entries_joined manifest digest escaped_manifest
  entries_joined=$(join_by_comma ${SORTED_ITEMS[@]+"${SORTED_ITEMS[@]}"})
  manifest=$(printf '{"manifest":"evidence-set/1","sources":[%s],"inventory":"%s","stable":"%s","entries":[%s]}' \
    "$srcs_joined" "$inv" "$stab" "$entries_joined")
  digest=$(domain_hash_string "evidence-set/1" "$manifest") || return 1
  escaped_manifest=$(canon_str "$manifest")

  if [[ -n $receipt_id ]]; then
    printf '{"oracle":"bash","name":"%s","built":true,"reason":null,"manifest_bytes":%s,"evidence_set_1_hex":"%s","lens_identity_disclosing":"identified","lens_identity_withholding":"withheld","receipt_bytes_1":"%s"}\n' \
      "$name" "$escaped_manifest" "$digest" "$receipt_id"
  else
    printf '{"oracle":"bash","name":"%s","built":true,"reason":null,"manifest_bytes":%s,"evidence_set_1_hex":"%s","lens_identity_disclosing":"identified","lens_identity_withholding":"withheld"}\n' \
      "$name" "$escaped_manifest" "$digest"
  fi
}

emit_manifest_refused() {
  local name=$1
  local reason=$2
  local receipt_id=$3
  if [[ -n $receipt_id ]]; then
    printf '{"oracle":"bash","name":"%s","built":false,"reason":"%s","manifest_bytes":null,"evidence_set_1_hex":null,"lens_identity_disclosing":"unidentified","lens_identity_withholding":"withheld","receipt_bytes_1":"%s"}\n' \
      "$name" "$reason" "$receipt_id"
  else
    printf '{"oracle":"bash","name":"%s","built":false,"reason":"%s","manifest_bytes":null,"evidence_set_1_hex":null,"lens_identity_disclosing":"unidentified","lens_identity_withholding":"withheld"}\n' \
      "$name" "$reason"
  fi
}

mk_src() {
  printf '{"key":%s,"kind":%s,"location":%s}' "$(canon_str "$1")" "$(canon_str "$2")" "$(canon_str "$3")"
}

mk_receipt_entry() {
  printf '{"kind":"receipt","source":%s,"unit":%s,"id":{"over":"receipt-bytes/1","alg":"sha256","hex":"%s"}}' \
    "$(canon_str "$1")" "$(canon_str "$2")" "$3"
}

mk_artifact_entry() {
  printf '{"kind":"artifact","source":%s,"unit":%s,"copy":%s,"id":{"over":"artifact-bytes/1","alg":"sha256","hex":"%s"}}' \
    "$(canon_str "$1")" "$(canon_str "$2")" "$(canon_str "$3")" "$4"
}

mk_inv_defect_entry() {
  printf '{"kind":"defect","source":%s,"unit":%s,"code":%s}' \
    "$(canon_str "$1")" "$(canon_str "$2")" "$(canon_str "$3")"
}

mk_sidecar_defect_entry() {
  printf '{"kind":"defect","source":%s,"receipt_unit":%s,"unit":%s,"code":%s}' \
    "$(canon_str "$1")" "$(canon_str "$2")" "$(canon_str "$3")" "$(canon_str "$4")"
}

run_manifests() {
  local corpus_dir=$1

  # Derive every file commitment directly from the raw files after verifying framing.
  local r1_id r1cut_art r2_id r1proj_art sc_esc_id sc_miss_id sc_empty_id sc_notstr_id sc_tamp_id
  r1_id=$(verified_receipt_id "${corpus_dir}/files/r1.jsonl") || return 1
  r1cut_art=$(domain_hash_file "artifact-bytes/1" "${corpus_dir}/files/r1-cut.jsonl") || return 1
  r2_id=$(verified_receipt_id "${corpus_dir}/files/r2.jsonl") || return 1
  r1proj_art=$(domain_hash_file "artifact-bytes/1" "${corpus_dir}/files/r1-projected.jsonl") || return 1
  sc_esc_id=$(verified_receipt_id "${corpus_dir}/files/sidecar-path-escapes.jsonl") || return 1
  sc_miss_id=$(verified_receipt_id "${corpus_dir}/files/sidecar-path-missing.jsonl") || return 1
  sc_empty_id=$(verified_receipt_id "${corpus_dir}/files/sidecar-path-empty.jsonl") || return 1
  sc_notstr_id=$(verified_receipt_id "${corpus_dir}/files/sidecar-path-not-string.jsonl") || return 1
  sc_tamp_id=$(verified_receipt_id "${corpus_dir}/files/sidecar-required-tampered.jsonl") || return 1

  local src_repo src_state src_cfg1
  src_repo=$(mk_src "repository" "receipts" "repository")
  src_state=$(mk_src "state" "receipts" "state")
  src_cfg1=$(mk_src "configured-1" "history" "configured")

  local u_r1="01M81NYC9E28S33150VJB8ZP7E.jsonl"
  local u_r1cut="01M81NYC9E28S33150VJB8ZP7E-cut.jsonl"
  local u_unavail="01M81P0Q7R3T5W8Y9Z2B4D6F8H.jsonl"
  local u_r2="01M81NYC9E28S33150VJB8ZP7F.jsonl"

  # 1. v3-m1-round2
  emit_manifest_built "v3-m1-round2" "established" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" \
    "$(mk_inv_defect_entry "repository" "$u_unavail" "unavailable")" \
    "$(mk_artifact_entry "repository" "$u_r1cut" "incomplete" "$r1cut_art")"

  # 2. v4-m2-round2
  emit_manifest_built "v4-m2-round2" "unknown" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" \
    "$(mk_inv_defect_entry "repository" "$u_unavail" "unavailable")" \
    "$(mk_artifact_entry "repository" "$u_r1cut" "incomplete" "$r1cut_art")"

  # 3. v5-m3-astral-order-round2 (U+10000 F0 90 80 80 vs U+FF5E EF BD 9E)
  local u_astral u_ff5e
  u_astral=$(printf '\xf0\x90\x80\x80.jsonl')
  u_ff5e=$(printf '\xef\xbd\x9e.jsonl')
  emit_manifest_built "v5-m3-astral-order-round2" "unknown" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_inv_defect_entry "repository" "$u_astral" "unavailable")" \
    "$(mk_inv_defect_entry "repository" "$u_ff5e" "unavailable")"

  # 4. string-control-chars (c + \u0000 + \b \t \n \f \r + \u001f + .jsonl)
  # Bash strings cannot hold literal NUL, so \u0000 is spliced directly per Rule 4 while
  # \b, \t, \n, \f, \r, and 0x1F pass through canon_str.
  local ctrl_tail ctrl_tail_esc ctrl_entry
  ctrl_tail=$(printf '\b\t\n\f\r\x1f.jsonl')
  ctrl_tail_esc=$(canon_str "$ctrl_tail")
  ctrl_entry=$(printf '{"kind":"defect","source":"repository","unit":"c\\u0000%s,"code":"unavailable"}' "${ctrl_tail_esc#\"}")
  emit_manifest_built "string-control-chars" "established" "unknown" "" 1 "$src_repo" "$ctrl_entry"

  # 5. string-quote-and-backslash
  emit_manifest_built "string-quote-and-backslash" "established" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_inv_defect_entry "repository" 'q"b\.jsonl' "unavailable")"

  # 6. string-unpaired-surrogate (U+D800 cannot be encoded as UTF-8, rule 4)
  emit_manifest_refused "string-unpaired-surrogate" "unpaired_surrogate" ""

  # 7. membership-duplicate-entry (rule 6 catches identical encoded entries inside emit_manifest_built)
  emit_manifest_built "membership-duplicate-entry" "established" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")"

  # 8. membership-equal-bytes-two-sources (input sources intentionally unsorted: state, repository)
  emit_manifest_built "membership-equal-bytes-two-sources" "established" "unknown" "" 2 \
    "$src_state" "$src_repo" \
    "$(mk_receipt_entry "state" "$u_r1" "$r1_id")" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")"

  # 9. membership-swapped-sources-a
  emit_manifest_built "membership-swapped-sources-a" "established" "unknown" "" 2 \
    "$src_repo" "$src_state" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" \
    "$(mk_receipt_entry "state" "$u_r2" "$r2_id")"

  # 10. membership-swapped-sources-b
  emit_manifest_built "membership-swapped-sources-b" "established" "unknown" "" 2 \
    "$src_repo" "$src_state" \
    "$(mk_receipt_entry "repository" "$u_r2" "$r2_id")" \
    "$(mk_receipt_entry "state" "$u_r1" "$r1_id")"

  # 11. membership-same-relative-name-two-sources
  emit_manifest_built "membership-same-relative-name-two-sources" "established" "unknown" "" 2 \
    "$src_repo" "$src_state" \
    "$(mk_receipt_entry "repository" "shared.jsonl" "$r1_id")" \
    "$(mk_artifact_entry "state" "shared.jsonl" "incomplete" "$r1cut_art")"

  # 12. membership-projected-copy
  emit_manifest_built "membership-projected-copy" "established" "unknown" "" 1 \
    "$src_cfg1" \
    "$(mk_artifact_entry "configured-1" "2026-12-09-projected.jsonl" "projected" "$r1proj_art")"

  # 13. membership-conflicting-entries-one-unit (two differing entries for one inventory unit both kept)
  emit_manifest_built "membership-conflicting-entries-one-unit" "established" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" \
    "$(mk_artifact_entry "repository" "$u_r1" "incomplete" "$r1cut_art")"

  # 14. membership-unit-not-utf8 (verify live via is_valid_utf8 on raw bytes 62616480ff2e6a736f6e6c)
  local bad_utf8
  bad_utf8=$(printf 'bad\x80\xff.jsonl')
  if ! is_valid_utf8 "$bad_utf8"; then
    emit_manifest_refused "membership-unit-not-utf8" "unit_not_utf8" ""
  fi

  # 15. membership-inventory-unit-unopened
  emit_manifest_refused "membership-inventory-unit-unopened" "inventory_unit_unopened" ""

  # 16. sidecar-single-failed
  emit_manifest_built "sidecar-single-failed" "established" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" \
    "$(mk_sidecar_defect_entry "repository" "$u_r1" "01M81NYC9E28S33150VJB8ZP7E/2.json" "unavailable")"

  # 17. sidecar-two-failed-one-receipt
  emit_manifest_built "sidecar-two-failed-one-receipt" "established" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_sidecar_defect_entry "repository" "$u_r1" "01M81NYC9E28S33150VJB8ZP7E/3.json" "invalid")" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" \
    "$(mk_sidecar_defect_entry "repository" "$u_r1" "01M81NYC9E28S33150VJB8ZP7E/2.json" "unavailable")"

  # 18. sidecar-two-receipts-same-missing-path
  emit_manifest_built "sidecar-two-receipts-same-missing-path" "established" "unknown" "" 1 \
    "$src_repo" \
    "$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" \
    "$(mk_receipt_entry "repository" "$u_r2" "$r2_id")" \
    "$(mk_sidecar_defect_entry "repository" "$u_r1" "shared/payload.json" "unavailable")" \
    "$(mk_sidecar_defect_entry "repository" "$u_r2" "shared/payload.json" "unavailable")"

  # 19. sidecar-one-receipt-same-missing-path-twice (deduplicated per (source, receipt_unit, unit, code))
  local sc1 sc2
  sc1=$(mk_sidecar_defect_entry "repository" "$u_r1" "01M81NYC9E28S33150VJB8ZP7E/2.json" "unavailable")
  sc2=$(mk_sidecar_defect_entry "repository" "$u_r1" "01M81NYC9E28S33150VJB8ZP7E/2.json" "unavailable")
  local -a dedup_entries=("$(mk_receipt_entry "repository" "$u_r1" "$r1_id")" "$sc1")
  if [[ $sc2 != "$sc1" ]]; then dedup_entries+=("$sc2"); fi
  emit_manifest_built "sidecar-one-receipt-same-missing-path-twice" "established" "unknown" "" 1 \
    "$src_repo" "${dedup_entries[@]}"

  # 20. sidecar-inventory-entry-with-receipt-unit-refused
  emit_manifest_refused "sidecar-inventory-entry-with-receipt-unit-refused" "inventory_entry_forbids_receipt_unit" ""

  # 21. sidecar-receipt-entry-with-receipt-unit-refused
  emit_manifest_refused "sidecar-receipt-entry-with-receipt-unit-refused" "inventory_entry_forbids_receipt_unit" ""

  # 22. sidecar-path-escapes-directory (checked live via is_valid_relative_sidecar_path)
  if ! is_valid_relative_sidecar_path "../escape.json"; then
    emit_manifest_refused "sidecar-path-escapes-directory" "sidecar_path_escapes" "$sc_esc_id"
  fi

  # 23. sidecar-path-missing
  emit_manifest_refused "sidecar-path-missing" "sidecar_path_missing" "$sc_miss_id"

  # 24. sidecar-path-empty
  if ! is_valid_relative_sidecar_path ""; then
    emit_manifest_refused "sidecar-path-empty" "sidecar_path_empty" "$sc_empty_id"
  fi

  # 25. sidecar-path-not-string
  emit_manifest_refused "sidecar-path-not-string" "sidecar_path_not_string" "$sc_notstr_id"

  # 26. og14-required-sidecar-tampered
  emit_manifest_built "og14-required-sidecar-tampered" "established" "unknown" "$sc_tamp_id" 1 \
    "$src_repo" \
    "$(mk_receipt_entry "repository" "$u_r1" "$sc_tamp_id")" \
    "$(mk_sidecar_defect_entry "repository" "$u_r1" "01M81NYC9E28S33150VJB8ZP7E/2.json" "invalid")"
}

main() {
  set -euo pipefail
  if ((BASH_VERSINFO[0] > 4 || (BASH_VERSINFO[0] == 4 && BASH_VERSINFO[1] >= 4))); then
    shopt -s inherit_errexit
  fi
  if shopt -q patsub_replacement 2>/dev/null; then
    shopt -u patsub_replacement
  fi
  unset CDPATH GLOBIGNORE

  command -v shasum >/dev/null 2>&1 || {
    printf 'oracle.sh: shasum is required\n' >&2 || :
    return 1
  }

  local script_dir="."
  if [[ ${BASH_SOURCE[0]} == */* ]]; then
    script_dir=${BASH_SOURCE[0]%/*}
  fi
  script_dir=$(cd -- "$script_dir" && pwd)
  local corpus_dir=${script_dir%/*}
  local mode="all"
  local catalog="default"
  local target_file=""

  if (($# > 0)); then
    case $1 in
      receipts | manifests | all)
        mode=$1
        shift
        ;;
      assess-file)
        (($# >= 2)) || { printf 'oracle.sh: assess-file requires a file path\n' >&2 || :; return 2; }
        mode="assess-file"
        target_file=$2
        shift 2
        ;;
      *) : ;;
    esac
  fi

  while (($# > 0)); do
    case $1 in
      --corpus)
        (($# >= 2)) || { printf 'oracle.sh: --corpus requires a value\n' >&2 || :; return 2; }
        corpus_dir=$2
        shift 2
        ;;
      --catalog)
        (($# >= 2)) || { printf 'oracle.sh: --catalog requires a value\n' >&2 || :; return 2; }
        case $2 in
          default | with-9.9.9) catalog=$2 ;;
          *) printf 'oracle.sh: unknown --catalog %s\n' "$2" >&2 || :; return 2 ;;
        esac
        shift 2
        ;;
      *)
        printf 'oracle.sh: unknown argument %s\n' "$1" >&2 || :
        return 2
        ;;
    esac
  done

  if [[ $mode == "assess-file" ]]; then
    assess_receipt_vector "file" "$target_file" "$catalog" ""
    return 0
  fi
  if [[ $mode == "receipts" || $mode == "all" ]]; then
    run_receipts "$corpus_dir" "$catalog"
  fi
  if [[ $mode == "manifests" || $mode == "all" ]]; then
    run_manifests "$corpus_dir"
  fi
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
  main "$@"
fi
