#!/usr/bin/env bash
# Hand-built Bash test oracle for spec/parley-vous-v0.3.md §2.4 and §2.5.
#
# Purpose:
#   Independently evaluates every receipt/artifact vector in conformance/identity/files/
#   and builds every canonical manifest from manifest-vectors.jsonl using only printf,
#   shasum, and Bash 3.2+ builtins (RFC 0001 task T15a, flyingrobots/parley-vous#561).
#   Stays permanently in the corpus as the hand-built oracle (ADR 0010, ruling A5).
#
# Required external tools: shasum (plus Bash builtins including printf).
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

# --- Low-level hashing helpers (printf + shasum + Bash builtins only) ---

sha256_file() {
  local file_path=$1
  local out
  out=$(shasum -a 256 < "$file_path") || return 1
  printf '%s' "${out%% *}"
}

domain_hash_file() {
  local over=$1
  local file_path=$2
  [[ -f $file_path && -r $file_path ]] || return 1
  local out seg=""
  out=$({
    printf 'parley-vous:%s\0' "$over"
    {
      while IFS= read -r -d '' seg; do
        printf '%s\0' "$seg"
      done
      if [[ -n $seg ]]; then
        printf '%s' "$seg"
      fi
    } < "$file_path"
  } | shasum -a 256) || return 1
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
STR_FIRST_SLASH=0
STR_JP_OK=1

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
# decode_cps: 0 = fast skip + metadata (CP_COUNT/LONE/CTRL/FIRST_SLASH/JP_OK),
#             1 = full STR_CPS + STR_PLAIN, 2 = fast STR_PLAIN only (no STR_CPS loop).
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
  STR_FIRST_SLASH=0
  STR_JP_OK=1

  local rest chunk ascii_prefix jp_seg ch b0 b1 b2 b3 esc u1 u2 cp k jp_expect=0
  while ((i < len)); do
    rest=${line:i}
    chunk=${rest%%[\"\\]*}
    if ((${#chunk} > 0)); then
      # Check if chunk is pure printable ASCII (0x20..0x7E).
      local run_chunk=""
      case $chunk in
        *[!\ -~]*)
          # Fast-skip any leading printable ASCII run before the control/multibyte byte.
          ascii_prefix=${chunk%%[!\ -~]*}
          if ((${#ascii_prefix} > 0)); then
            run_chunk=$ascii_prefix
          fi
          ;;
        *)
          run_chunk=$chunk
          ;;
      esac
      if [[ -n $run_chunk ]]; then
        if ((STR_CP_COUNT == 0)); then
          if [[ ${run_chunk:0:1} == '/' ]]; then STR_FIRST_SLASH=1; else STR_JP_OK=0; fi
        fi
        if ((STR_JP_OK == 1)); then
          jp_seg=$run_chunk
          if ((jp_expect == 1)); then
            if [[ ${jp_seg:0:1} != '0' && ${jp_seg:0:1} != '1' ]]; then STR_JP_OK=0; fi
            jp_expect=0
            jp_seg=${jp_seg:1}
          fi
          if [[ $jp_seg == *~* ]]; then
            if [[ $jp_seg == *~[!01]* ]]; then STR_JP_OK=0; fi
            if [[ $jp_seg == *~ ]]; then jp_expect=1; fi
          fi
        fi
        STR_CP_COUNT=$((STR_CP_COUNT + ${#run_chunk}))
        if ((decode_cps == 1 || decode_cps == 2)); then
          STR_PLAIN="${STR_PLAIN}${run_chunk}"
        fi
        if ((decode_cps == 1)); then
          k=0
          while ((k < ${#run_chunk})); do
            byte_ord "${run_chunk:k:1}"
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${ORD}"; else STR_CPS="${ORD}"; fi
            k=$((k + 1))
          done
        fi
        i=$((i + ${#run_chunk}))
        continue
      fi
    fi

    ch=${line:i:1}
    if [[ $ch == '"' ]]; then
      if ((jp_expect == 1)); then STR_JP_OK=0; fi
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
          if ((STR_CP_COUNT == 0)); then
            if ((cp == 47)); then STR_FIRST_SLASH=1; else STR_JP_OK=0; fi
          fi
          if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1 || decode_cps == 2)); then
            STR_PLAIN="${STR_PLAIN}${esc}"
          fi
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
          fi
          i=$((i + 1))
          ;;
        b)
          if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
          if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},8"; else STR_CPS="8"; fi
          fi
          i=$((i + 1))
          ;;
        f)
          if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
          if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},12"; else STR_CPS="12"; fi
          fi
          i=$((i + 1))
          ;;
        n)
          if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
          if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},10"; else STR_CPS="10"; fi
          fi
          i=$((i + 1))
          ;;
        r)
          if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
          if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
          STR_HAS_CTRL=1
          STR_CP_COUNT=$((STR_CP_COUNT + 1))
          if ((decode_cps == 1)); then
            if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},13"; else STR_CPS="13"; fi
          fi
          i=$((i + 1))
          ;;
        t)
          if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
          if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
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
                if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
                if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
                STR_CP_COUNT=$((STR_CP_COUNT + 1))
                if ((decode_cps == 1 || decode_cps == 2)); then
                  append_utf8_plain "$cp"
                fi
                if ((decode_cps == 1)); then
                  if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
                fi
                i=$((i + 6))
                continue
              fi
            fi
            if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
            if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
            STR_LONE=1
            STR_CP_COUNT=$((STR_CP_COUNT + 1))
            if ((decode_cps == 1)); then
              if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${u1}"; else STR_CPS="${u1}"; fi
            fi
          elif ((u1 >= 56320 && u1 <= 57343)); then
            if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
            if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
            STR_LONE=1
            STR_CP_COUNT=$((STR_CP_COUNT + 1))
            if ((decode_cps == 1)); then
              if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${u1}"; else STR_CPS="${u1}"; fi
            fi
          else
            if ((STR_CP_COUNT == 0)); then
              if ((u1 == 47)); then STR_FIRST_SLASH=1; else STR_JP_OK=0; fi
            fi
            if ((jp_expect == 1)); then
              if ((u1 != 48 && u1 != 49)); then STR_JP_OK=0; fi
              jp_expect=0
            elif ((u1 == 126)); then
              jp_expect=1
            fi
            STR_CP_COUNT=$((STR_CP_COUNT + 1))
            if ((u1 < 32)); then
              STR_HAS_CTRL=1
            elif ((decode_cps == 1 || decode_cps == 2)); then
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
      if ((STR_CP_COUNT == 0)); then
        if ((b0 == 47)); then STR_FIRST_SLASH=1; else STR_JP_OK=0; fi
      fi
      if ((jp_expect == 1)); then
        if ((b0 != 48 && b0 != 49)); then STR_JP_OK=0; fi
        jp_expect=0
      elif ((b0 == 126)); then
        jp_expect=1
      fi
      STR_CP_COUNT=$((STR_CP_COUNT + 1))
      if ((decode_cps == 1 || decode_cps == 2)); then
        STR_PLAIN="${STR_PLAIN}${ch}"
      fi
      if ((decode_cps == 1)); then
        if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${b0}"; else STR_CPS="${b0}"; fi
      fi
      i=$((i + 1))
    elif ((b0 <= 223)); then
      if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
      if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
      byte_ord "${line:i+1:1}"; b1=$ORD
      cp=$((((b0 & 31) << 6) | (b1 & 63)))
      STR_CP_COUNT=$((STR_CP_COUNT + 1))
      if ((decode_cps == 1 || decode_cps == 2)); then
        STR_PLAIN="${STR_PLAIN}${line:i:2}"
      fi
      if ((decode_cps == 1)); then
        if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
      fi
      i=$((i + 2))
    elif ((b0 <= 239)); then
      if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
      if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
      byte_ord "${line:i+1:1}"; b1=$ORD
      byte_ord "${line:i+2:1}"; b2=$ORD
      cp=$((((b0 & 15) << 12) | ((b1 & 63) << 6) | (b2 & 63)))
      STR_CP_COUNT=$((STR_CP_COUNT + 1))
      if ((decode_cps == 1 || decode_cps == 2)); then
        STR_PLAIN="${STR_PLAIN}${line:i:3}"
      fi
      if ((decode_cps == 1)); then
        if [[ -n $STR_CPS ]]; then STR_CPS="${STR_CPS},${cp}"; else STR_CPS="${cp}"; fi
      fi
      i=$((i + 3))
    else
      if ((STR_CP_COUNT == 0)); then STR_JP_OK=0; fi
      if ((jp_expect == 1)); then STR_JP_OK=0; jp_expect=0; fi
      byte_ord "${line:i+1:1}"; b1=$ORD
      byte_ord "${line:i+2:1}"; b2=$ORD
      byte_ord "${line:i+3:1}"; b3=$ORD
      cp=$((((b0 & 7) << 18) | ((b1 & 63) << 12) | ((b2 & 63) << 6) | (b3 & 63)))
      STR_CP_COUNT=$((STR_CP_COUNT + 1))
      if ((decode_cps == 1 || decode_cps == 2)); then
        STR_PLAIN="${STR_PLAIN}${line:i:4}"
      fi
      if ((decode_cps == 1)); then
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
    if [[ $ch == ' ' || $ch == $'\t' || $ch == $'\r' || $ch == $'\n' ]]; then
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
      if [[ $ch == ' ' || $ch == $'\t' || $ch == $'\r' || $ch == $'\n' ]]; then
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
                $curkey == "$CP_SIG_EVENT" || $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_CODE" ]]; then
            need_decode=1
          elif [[ $curkey == "$CP_SIG_PATH" ]]; then
            need_decode=2
          fi
        elif [[ $role == "input_item" ]]; then
          if [[ $curkey == "$CP_SIG_SHA256" || $curkey == "$CP_SIG_ERROR" ]]; then
            need_decode=1
          fi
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
              if ((STR_CP_COUNT >= 2 && STR_FIRST_SLASH == 1)); then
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
              if ((STR_CP_COUNT >= 1 && STR_JP_OK == 1)); then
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
          if ((STR_CP_COUNT == 0 || STR_JP_OK == 0)); then hr_bad=1; fi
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
    if [[ $ch == ' ' || $ch == $'\t' || $ch == $'\r' || $ch == $'\n' ]]; then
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
# When count_lf == 0, skips LF counting and captures raw bytes into FILE_CONTENT when NUL-free.
FILE_LEN=0
FILE_HAS_NUL=0
FILE_LAST_BYTE=""
FILE_LF_COUNT=0
FILE_CONTENT=""
inspect_file_raw() {
  local file_path=$1
  local count_lf=${2:-1}
  local seg="" no_lf="" seg_len=0
  FILE_LEN=0
  FILE_HAS_NUL=0
  FILE_LAST_BYTE=""
  FILE_LF_COUNT=0
  FILE_CONTENT=""
  while IFS= read -r -d '' seg; do
    seg_len=${#seg}
    FILE_LEN=$((FILE_LEN + seg_len + 1))
    FILE_HAS_NUL=1
    FILE_LAST_BYTE="NUL"
    if ((count_lf == 1)); then
      no_lf=${seg//$'\n'/}
      FILE_LF_COUNT=$((FILE_LF_COUNT + seg_len - ${#no_lf}))
    fi
  done < "$file_path"
  seg_len=${#seg}
  FILE_LEN=$((FILE_LEN + seg_len))
  if ((seg_len > 0)); then
    FILE_LAST_BYTE=${seg:seg_len-1:1}
    if ((count_lf == 1)); then
      no_lf=${seg//$'\n'/}
      FILE_LF_COUNT=$((FILE_LF_COUNT + seg_len - ${#no_lf}))
    elif ((FILE_HAS_NUL == 0)); then
      FILE_CONTENT=$seg
    fi
  fi
}

# Pure-Bash contained symlink resolution: walks physical (non-symlink) entries under $1
# and matches inode/device via `-ef` without reading a byte of any out-of-bundle target.
SC_RESOLVED_TARGET=""
find_contained_symlink_target() {
  local base_real=$1
  local sym_path=$2
  SC_RESOLVED_TARGET=""
  [[ -f $sym_path && -r $sym_path ]] || return 1

  local -a stack=("$base_real")
  local top=0 cur prefix entry
  while ((top >= 0)); do
    cur=${stack[top]}
    top=$((top - 1))
    if [[ $cur == "/" ]]; then prefix=""; else prefix=$cur; fi
    for entry in "${prefix}"/* "${prefix}"/.*; do
      if [[ $entry == "${prefix}/." || $entry == "${prefix}/.." ]]; then
        continue
      fi
      if [[ ! -e $entry && ! -L $entry ]]; then
        continue
      fi
      if [[ -L $entry ]]; then
        continue
      fi
      if [[ -d $entry ]]; then
        top=$((top + 1))
        stack[top]=$entry
      elif [[ -f $entry && -r $entry && $sym_path -ef $entry ]]; then
        SC_RESOLVED_TARGET=$entry
        return 0
      fi
    done
  done
  return 1
}

# Validate known non-structural schemas (shared by receipt lines and restored sidecar records).
validate_nonstructural_known_record() {
  local pair_key=$1
  case $pair_key in
    parley-vous.receipt.step@1.0.0)
      ((SCAN_SCHEMA_KEY_CNT == 2)) && [[ $SCAN_EVENT_CPS == "$CP_SIG_EV_STEP" ]] && \
        ((SCAN_DECISION_OK == 1 && SCAN_BECAUSE_OK == 1)) && \
        ((SCAN_DETAIL_PRESENT == 0 || SCAN_DETAIL_OK == 1))
      ;;
    parley-vous.receipt.inputs@1.0.0)
      ((SCAN_SCHEMA_KEY_CNT == 2)) && [[ $SCAN_EVENT_CPS == "$CP_SIG_EV_INPUTS" ]] && \
        ((SCAN_INPUTS_OK == 1)) && \
        ((SCAN_INV_PRESENT == 0 || SCAN_INV_OK == 1))
      ;;
    parley-vous.error@1.0.0)
      ((SCAN_SCHEMA_KEY_CNT == 2)) && [[ $SCAN_EVENT_CPS == "$CP_SIG_EV_ERROR" ]] && \
        ((SCAN_CODE_OK == 1 && SCAN_PROBLEM_OK == 1)) && \
        ((SCAN_REMEDY_PRESENT == 0 || SCAN_REMEDY_OK == 1)) && \
        ((SCAN_REMEDY_TARGET_PRESENT == 0 || SCAN_REMEDY_TARGET_OK == 1)) && \
        ((SCAN_RETRYABLE_PRESENT == 0 || SCAN_RETRYABLE_OK == 1))
      ;;
    parley-vous.warning@1.0.0)
      ((SCAN_SCHEMA_KEY_CNT == 2)) && [[ $SCAN_EVENT_CPS == "$CP_SIG_EV_WARNING" ]] && \
        ((SCAN_CODE_OK == 1 && SCAN_PROBLEM_OK == 1)) && \
        ((SCAN_REMEDY_PRESENT == 0 || SCAN_REMEDY_OK == 1)) && \
        ((SCAN_REMEDY_TARGET_PRESENT == 0 || SCAN_REMEDY_TARGET_OK == 1))
      ;;
    *)
      return 1
      ;;
  esac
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
  local -a sc_sources=() sc_paths=() sc_bytes=() sc_shas=()
  local has_undecided=0 has_invalid=0 has_unknown_schema=0 seen_redaction=0
  local end_status="" end_redacted="" sidecar_ok=1
  local receipt_seqs=" " sidecar_sources=" "
  local receipt_seq_cnt=0 sidecar_src_cnt=0
  local has_prev_seq=0 prev_seq=0 has_last_seq=0 last_seq=0
  local idx=0 id_ascii ver_ascii pair_key
  local step2_failed=0 line_undecided=0 line_ok=0

  while ((idx < line_count)); do
    scan_json_line "${lines[idx]}"
    line_ok=1
    if [[ $SCAN_STATUS != "ok" ]] || ((SCAN_REPEATED_GRAMMAR == 1 || SCAN_RUN_IS_STR == 0)); then
      step2_failed=1
      line_ok=0
    elif ((idx == 0)); then
      expected_run=$SCAN_RUN_CPS
    elif [[ $SCAN_RUN_CPS != "$expected_run" ]]; then
      step2_failed=1
    fi
    # Spec §2.4: a line this reader cannot decide makes a failed framing undecided, never not framed.
    # A correctly framed file whose lines exceed the decision limit stays framed; structural validity is undecided.
    if ((line_ok == 1)) && ((SCAN_MAX_DEPTH > 127 || SCAN_HAS_LONE_SURR == 1)); then
      line_undecided=1
    fi

    if ((line_ok == 1)); then
      l_sc_obj[idx]=$SCAN_SCHEMA_IS_OBJ
      l_sc_id_str[idx]=$SCAN_SCHEMA_ID_IS_STR
      l_sc_id_cps[idx]=$SCAN_SCHEMA_ID_CPS
      l_sc_ver_str[idx]=$SCAN_SCHEMA_VER_IS_STR
    else
      l_sc_obj[idx]=0
      l_sc_id_str[idx]=0
      l_sc_id_cps[idx]=""
      l_sc_ver_str[idx]=0
      idx=$((idx + 1))
      continue
    fi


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
      # Spec §1.3: every line carries a non-empty string event, including a schema this reader does not hold.
      if [[ -z $SCAN_EVENT_CPS ]]; then
        has_invalid=1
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
        parley-vous.receipt.step@1.0.0 | parley-vous.receipt.inputs@1.0.0 | parley-vous.error@1.0.0 | parley-vous.warning@1.0.0)
          if ! validate_nonstructural_known_record "$pair_key"; then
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
            sc_sources+=("$SCAN_SC_SOURCE_RAW")
            sc_paths+=("$SCAN_SC_PATH")
            sc_bytes+=("$SCAN_SC_BYTES_RAW")
            sc_shas+=("$SCAN_SC_SHA")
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

  if ((step2_failed == 1)); then
    if ((line_undecided == 1)); then
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"undecided","failed_step":null,"receipt_bytes_1":null,"structural_validity":"undecided","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    else
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":2,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    fi
    return 0
  fi

  # Step 3: first line is parley-vous.receipt.head with string version.
  if ((l_sc_obj[0] == 0 || l_sc_id_str[0] == 0 || l_sc_ver_str[0] == 0)) || [[ ${l_sc_id_cps[0]} != "$CP_SIG_HEAD" ]]; then
    if ((line_undecided == 1)); then
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"undecided","failed_step":null,"receipt_bytes_1":null,"structural_validity":"undecided","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    else
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":3,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    fi
    return 0
  fi

  # Step 4: last line is parley-vous.end with string version.
  local last=$((line_count - 1))
  if ((l_sc_obj[last] == 0 || l_sc_id_str[last] == 0 || l_sc_ver_str[last] == 0)) || [[ ${l_sc_id_cps[last]} != "$CP_SIG_END" ]]; then
    if ((line_undecided == 1)); then
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"undecided","failed_step":null,"receipt_bytes_1":null,"structural_validity":"undecided","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    else
      printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":4,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
        "$name" "$byte_len" "$raw_sha" "$artifact_sha"
    fi
    return 0
  fi

  # Step 5: no line before the last has _schema.id == parley-vous.end.
  idx=0
  while ((idx < last)); do
    if ((l_sc_obj[idx] == 1 && l_sc_id_str[idx] == 1)) && [[ ${l_sc_id_cps[idx]} == "$CP_SIG_END" ]]; then
      if ((line_undecided == 1)); then
        printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"undecided","failed_step":null,"receipt_bytes_1":null,"structural_validity":"undecided","reuse_eligible":false}\n' \
          "$name" "$byte_len" "$raw_sha" "$artifact_sha"
      else
        printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"not_framed","failed_step":5,"receipt_bytes_1":null,"structural_validity":"invalid","reuse_eligible":false}\n' \
          "$name" "$byte_len" "$raw_sha" "$artifact_sha"
      fi
      return 0
    fi
    idx=$((idx + 1))
  done

  local receipt_sha
  receipt_sha=$(domain_hash_file "receipt-bytes/1" "$file_path") || return 1

  # Spec §1.3 & §5: receipt line seqs plus sidecar source records must cover 1..=end.seq
  # without gaps or repeats.
  if ((has_undecided == 0 && has_invalid == 0 && has_unknown_schema == 0)); then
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

  # Sidecar filesystem & restored-record verification happens strictly after framing,
  # structural validity, and commitment checks succeed, with physical containment verified
  # via Bash builtins (cd -P, pwd -P, -L, -ef) before reading any byte.
  local commitment_ok=1
  if [[ -n $expected_commitment && $receipt_sha != "$expected_commitment" ]]; then
    commitment_ok=0
  fi
  if [[ $validity == "valid" && $end_status == "0" && $end_redacted == "false" ]] && ((seen_redaction == 0 && commitment_ok == 1 && ${#sc_paths[@]} > 0)); then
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
      local sc_i=0 sc_full sc_parent sc_leaf parent_real sc_target sc_read_target sc_len sc_actual_sha sc_id sc_ver sc_pair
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
        sc_read_target=$sc_target
        if [[ -L $sc_target ]]; then
          if ! find_contained_symlink_target "$base_real" "$sc_target"; then
            sidecar_ok=0
            break
          fi
          sc_read_target=$SC_RESOLVED_TARGET
        elif [[ ! -f $sc_target || ! -r $sc_target ]]; then
          sidecar_ok=0
          break
        fi
        if ! inspect_file_raw "$sc_read_target" 0 2>/dev/null; then
          sidecar_ok=0
          break
        fi
        sc_len=$FILE_LEN
        if ! sc_actual_sha=$(sha256_file "$sc_read_target" 2>/dev/null); then
          sidecar_ok=0
          break
        fi
        if [[ $sc_len != "${sc_bytes[sc_i]}" || $sc_actual_sha != "${sc_shas[sc_i]}" ]] || ((FILE_HAS_NUL == 1)); then
          sidecar_ok=0
          break
        fi
        # Validate restored sidecar record (spec §5 & §5.3) before allowing reuse.
        scan_json_line "$FILE_CONTENT"
        if [[ $SCAN_STATUS != "ok" ]] || ((SCAN_ANY_REPEATED == 1 || SCAN_HAS_LONE_SURR == 1 || SCAN_MAX_DEPTH > 127 || SCAN_RUN_IS_STR == 0)) || \
           [[ $SCAN_RUN_CPS != "$expected_run" ]] || \
           ! is_exact_nonneg_int "$SCAN_T_RAW" || \
           ! is_exact_pos_int "$SCAN_SEQ_RAW" || \
           [[ $SCAN_SEQ_RAW != "${sc_sources[sc_i]}" ]] || \
           [[ -z $SCAN_EVENT_CPS || $SCAN_EVENT_CPS == "$CP_SIG_EV_REDACTION" ]] || \
           ((SCAN_SCHEMA_IS_OBJ == 0 || SCAN_SCHEMA_ID_IS_STR == 0 || SCAN_SCHEMA_VER_IS_STR == 0 || SCAN_SCHEMA_KEY_CNT != 2)); then
          sidecar_ok=0
          break
        fi
        sc_id=$(cps_to_ascii "$SCAN_SCHEMA_ID_CPS")
        sc_ver=$(cps_to_ascii "$SCAN_SCHEMA_VER_CPS")
        sc_pair="${sc_id}@${sc_ver}"
        if ! validate_nonstructural_known_record "$sc_pair"; then
          sidecar_ok=0
          break
        fi
        sc_i=$((sc_i + 1))
      done
    fi
  fi

  local reuse="false"
  if [[ $validity == "valid" && $end_status == "0" && $end_redacted == "false" ]] && ((seen_redaction == 0 && commitment_ok == 1 && sidecar_ok == 1)); then
    reuse="true"
  fi

  printf '{"oracle":"bash","name":"%s","bytes":%d,"raw_sha256":"%s","artifact_bytes_1":"%s","framing":"framed","failed_step":null,"receipt_bytes_1":"%s","structural_validity":"%s","reuse_eligible":%s}\n' \
    "$name" "$byte_len" "$raw_sha" "$artifact_sha" "$receipt_sha" "$validity" "$reuse"
}

# Top-level string field of one hand-written corpus row. The identity corpus writes
# name, file, and expected_commitment before the free-text because field, and those
# values contain no quotation mark.
json_string_field() {
  local line=$1
  local key=$2
  local needle="\"${key}\":\""
  JSON_FIELD=""
  JSON_FIELD_FOUND=0
  case $line in
    *"$needle"*)
      local rest=${line#*"$needle"}
      local j=0 ch
      JSON_FIELD=""
      while ((j < ${#rest})); do
        ch=${rest:j:1}
        [[ $ch == '"' ]] && break
        JSON_FIELD="${JSON_FIELD}${ch}"
        j=$((j + 1))
      done
      JSON_FIELD_FOUND=1
      ;;
  esac
}

# Live digest of a named receipt, and the sidecar outcome observed beside it.
# Resolution does not depend on reuse eligibility. OBS_DIGEST is empty when the file does not frame.
OBS_DIGEST=""
OBS_SIDECAR="none"
observe_named_receipt() {
  local file_path=$1
  local catalog=$2
  local assessed_line receipt_rest
  OBS_DIGEST=""
  OBS_SIDECAR="none"
  assessed_line=$(assess_receipt_vector "verify" "$file_path" "$catalog" "") || return 1
  if [[ $assessed_line == *'"receipt_bytes_1":"'* ]]; then
    receipt_rest=${assessed_line#*'"receipt_bytes_1":"'}
    local digest_j=0 digest_ch
    OBS_DIGEST=""
    while ((digest_j < ${#receipt_rest})); do
      digest_ch=${receipt_rest:digest_j:1}
      [[ $digest_ch == '"' ]] && break
      OBS_DIGEST="${OBS_DIGEST}${digest_ch}"
      digest_j=$((digest_j + 1))
    done
  fi
  [[ -n $OBS_DIGEST ]] || return 0

  local sc_dir="."
  if [[ $file_path == */* ]]; then
    sc_dir=${file_path%/*}
    [[ -n $sc_dir ]] || sc_dir="/"
  fi
  local cur_line id_ascii
  local saw_sidecar=0
  while IFS= read -r cur_line || [[ -n $cur_line ]]; do
    [[ -n $cur_line ]] || continue
    scan_json_line "$cur_line"
    [[ $SCAN_STATUS == "ok" ]] || continue
    ((SCAN_SCHEMA_IS_OBJ == 1 && SCAN_SCHEMA_ID_IS_STR == 1)) || continue
    id_ascii=$(cps_to_ascii "$SCAN_SCHEMA_ID_CPS")
    [[ $id_ascii == "parley-vous.sidecar" ]] || continue
    saw_sidecar=1
    if ((SCAN_SC_PATH_IS_STR == 0)); then
      case $cur_line in
        *'"path":'*) OBS_SIDECAR="path_not_string" ;;
        *) OBS_SIDECAR="path_missing" ;;
      esac
      return 0
    fi
    if ((SCAN_SC_PATH_CP_COUNT == 0)) || [[ -z $SCAN_SC_PATH ]]; then
      OBS_SIDECAR="path_empty"
      return 0
    fi
    if ! is_valid_relative_sidecar_path "$SCAN_SC_PATH" "$SCAN_SC_PATH_HAS_CTRL" "$SCAN_SC_PATH_CP_COUNT"; then
      OBS_SIDECAR="path_escapes"
      return 0
    fi
    local sc_full sc_parent sc_leaf parent_real base_real base_prefix sc_target sc_read_target sc_len sc_actual_sha
    if [[ $sc_dir == "/" ]]; then
      sc_full="/${SCAN_SC_PATH}"
    else
      sc_full="${sc_dir}/${SCAN_SC_PATH}"
    fi
    if [[ ! -e $sc_full && ! -L $sc_full ]]; then
      if [[ $OBS_SIDECAR != "invalid" ]]; then OBS_SIDECAR="unavailable"; fi
      continue
    fi
    if ! base_real=$(cd -P -- "$sc_dir" 2>/dev/null && pwd -P); then
      OBS_SIDECAR="unavailable"
      continue
    fi
    if [[ $base_real == "/" ]]; then base_prefix="/"; else base_prefix="${base_real}/"; fi
    sc_parent=${sc_full%/*}
    [[ -n $sc_parent ]] || sc_parent="/"
    sc_leaf=${sc_full##*/}
    if ! parent_real=$(cd -P -- "$sc_parent" 2>/dev/null && pwd -P); then
      OBS_SIDECAR="unavailable"
      continue
    fi
    if [[ $parent_real != "$base_real" && $parent_real != "${base_prefix}"* ]]; then
      OBS_SIDECAR="path_escapes"
      return 0
    fi
    if [[ $parent_real == "/" ]]; then
      sc_target="/${sc_leaf}"
    else
      sc_target="${parent_real}/${sc_leaf}"
    fi
    sc_read_target=$sc_target
    if [[ -L $sc_target ]]; then
      if ! find_contained_symlink_target "$base_real" "$sc_target"; then
        OBS_SIDECAR="path_escapes"
        return 0
      fi
      sc_read_target=$SC_RESOLVED_TARGET
    elif [[ ! -f $sc_target || ! -r $sc_target ]]; then
      if [[ $OBS_SIDECAR != "invalid" ]]; then OBS_SIDECAR="unavailable"; fi
      continue
    fi
    if ! inspect_file_raw "$sc_read_target" 0 2>/dev/null; then
      if [[ $OBS_SIDECAR != "invalid" ]]; then OBS_SIDECAR="unavailable"; fi
      continue
    fi
    sc_len=$FILE_LEN
    if ! sc_actual_sha=$(sha256_file "$sc_read_target" 2>/dev/null); then
      if [[ $OBS_SIDECAR != "invalid" ]]; then OBS_SIDECAR="unavailable"; fi
      continue
    fi
    if [[ $sc_len != "$SCAN_SC_BYTES_RAW" || $sc_actual_sha != "$SCAN_SC_SHA" ]]; then
      if [[ $OBS_SIDECAR != "unavailable" ]]; then OBS_SIDECAR="invalid"; fi
      continue
    fi
    if [[ $OBS_SIDECAR == "none" ]]; then OBS_SIDECAR="resolved"; fi
  done < "$file_path"
  if ((saw_sidecar == 0)); then OBS_SIDECAR="none"; fi
}

run_receipts() {
  local corpus_dir=$1
  local catalog=$2
  local vec_file="${corpus_dir}/receipt-vectors.jsonl"
  local cur_line vec_name rel_file expected
  while IFS= read -r cur_line || [[ -n $cur_line ]]; do
    [[ -n $cur_line ]] || continue
    json_string_field "$cur_line" "name"
    ((JSON_FIELD_FOUND == 1)) || return 1
    vec_name=$JSON_FIELD
    json_string_field "$cur_line" "file"
    ((JSON_FIELD_FOUND == 1)) || return 1
    rel_file=$JSON_FIELD
    expected=""
    json_string_field "$cur_line" "expected_commitment"
    if ((JSON_FIELD_FOUND == 1)); then expected=$JSON_FIELD; fi
    assess_receipt_vector "$vec_name" "${corpus_dir}/${rel_file}" "$catalog" "$expected"
  done < "$vec_file"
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
  local input=("$@")
  local n=${#input[@]}
  local i=0 j key placed
  local next=()
  SORTED_ITEMS=()
  while ((i < n)); do
    key=${input[i]}
    next=()
    placed=0
    j=0
    while ((j < ${#SORTED_ITEMS[@]})); do
      if ((placed == 0)) && [[ $key < "${SORTED_ITEMS[j]}" ]]; then
        next+=("$key")
        placed=1
      fi
      next+=("${SORTED_ITEMS[j]}")
      j=$((j + 1))
    done
    if ((placed == 0)); then
      next+=("$key")
    fi
    SORTED_ITEMS=("${next[@]}")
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
  local name_json=$1
  local inv_json=$2
  local stab_json=$3
  local has_receipt_id=$4
  local receipt_id=$5
  local src_count=$6
  shift 6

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
      emit_manifest_refused "$name_json" "duplicate_entry_bytes" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    i=$((i + 1))
  done

  local entries_joined manifest digest escaped_manifest
  entries_joined=$(join_by_comma ${SORTED_ITEMS[@]+"${SORTED_ITEMS[@]}"})
  manifest=$(printf '{"manifest":"evidence-set/1","sources":[%s],"inventory":%s,"stable":%s,"entries":[%s]}' \
    "$srcs_joined" "$inv_json" "$stab_json" "$entries_joined")
  digest=$(domain_hash_string "evidence-set/1" "$manifest") || return 1
  escaped_manifest=$(canon_str "$manifest")

  if ((has_receipt_id == 1)); then
    if [[ -n $receipt_id ]]; then
      printf '{"oracle":"bash","name":%s,"built":true,"reason":null,"manifest_bytes":%s,"evidence_set_1_hex":"%s","lens_identity_disclosing":"identified","lens_identity_withholding":"withheld","receipt_bytes_1":"%s"}\n' \
        "$name_json" "$escaped_manifest" "$digest" "$receipt_id"
    else
      printf '{"oracle":"bash","name":%s,"built":true,"reason":null,"manifest_bytes":%s,"evidence_set_1_hex":"%s","lens_identity_disclosing":"identified","lens_identity_withholding":"withheld","receipt_bytes_1":null}\n' \
        "$name_json" "$escaped_manifest" "$digest"
    fi
  else
    printf '{"oracle":"bash","name":%s,"built":true,"reason":null,"manifest_bytes":%s,"evidence_set_1_hex":"%s","lens_identity_disclosing":"identified","lens_identity_withholding":"withheld"}\n' \
      "$name_json" "$escaped_manifest" "$digest"
  fi
}

emit_manifest_refused() {
  local name_json=$1
  local reason=$2
  local has_receipt_id=$3
  local receipt_id=$4
  if ((has_receipt_id == 1)); then
    if [[ -n $receipt_id ]]; then
      printf '{"oracle":"bash","name":%s,"built":false,"reason":"%s","manifest_bytes":null,"evidence_set_1_hex":null,"lens_identity_disclosing":"unidentified","lens_identity_withholding":"withheld","receipt_bytes_1":"%s"}\n' \
        "$name_json" "$reason" "$receipt_id"
    else
      printf '{"oracle":"bash","name":%s,"built":false,"reason":"%s","manifest_bytes":null,"evidence_set_1_hex":null,"lens_identity_disclosing":"unidentified","lens_identity_withholding":"withheld","receipt_bytes_1":null}\n' \
        "$name_json" "$reason"
    fi
  else
    printf '{"oracle":"bash","name":%s,"built":false,"reason":"%s","manifest_bytes":null,"evidence_set_1_hex":null,"lens_identity_disclosing":"unidentified","lens_identity_withholding":"withheld"}\n' \
      "$name_json" "$reason"
  fi
}

# --- Pure-Bash dynamic manifest-vectors.jsonl parser & evaluator ---

MV_LINE=""
MV_LEN=0
MV_POS=0
MV_STR_CANON=""
MV_STR_PLAIN=""
MV_STR_LONE=0
MV_STR_HAS_CTRL=0
MV_STR_CP_COUNT=0

mv_skip_ws() {
  local ch
  while ((MV_POS < MV_LEN)); do
    ch=${MV_LINE:MV_POS:1}
    if [[ $ch == ' ' || $ch == $'\t' || $ch == $'\r' || $ch == $'\n' ]]; then
      MV_POS=$((MV_POS + 1))
    else
      break
    fi
  done
}

mv_append_canon_cp() {
  local cp=$1
  local esc h0 h1 h2 h3 ch_u
  MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + 1))
  if ((cp == 34)); then
    MV_STR_CANON="${MV_STR_CANON}\\\""
    MV_STR_PLAIN="${MV_STR_PLAIN}\""
  elif ((cp == 92)); then
    MV_STR_CANON="${MV_STR_CANON}\\\\"
    MV_STR_PLAIN="${MV_STR_PLAIN}\\"
  elif ((cp == 8)); then
    MV_STR_CANON="${MV_STR_CANON}\\b"
    MV_STR_HAS_CTRL=1
  elif ((cp == 9)); then
    MV_STR_CANON="${MV_STR_CANON}\\t"
    MV_STR_HAS_CTRL=1
  elif ((cp == 10)); then
    MV_STR_CANON="${MV_STR_CANON}\\n"
    MV_STR_HAS_CTRL=1
  elif ((cp == 12)); then
    MV_STR_CANON="${MV_STR_CANON}\\f"
    MV_STR_HAS_CTRL=1
  elif ((cp == 13)); then
    MV_STR_CANON="${MV_STR_CANON}\\r"
    MV_STR_HAS_CTRL=1
  elif ((cp < 32)); then
    printf -v esc '\\u00%02x' "$cp"
    MV_STR_CANON="${MV_STR_CANON}${esc}"
    MV_STR_HAS_CTRL=1
  elif ((cp <= 127)); then
    printf -v h0 '%02x' "$cp"
    printf -v ch_u '%b' "\\x${h0}"
    MV_STR_CANON="${MV_STR_CANON}${ch_u}"
    MV_STR_PLAIN="${MV_STR_PLAIN}${ch_u}"
  elif ((cp <= 2047)); then
    printf -v h0 '%02x' "$((192 | (cp >> 6)))"
    printf -v h1 '%02x' "$((128 | (cp & 63)))"
    printf -v ch_u '%b' "\\x${h0}\\x${h1}"
    MV_STR_CANON="${MV_STR_CANON}${ch_u}"
    MV_STR_PLAIN="${MV_STR_PLAIN}${ch_u}"
  elif ((cp <= 65535)); then
    printf -v h0 '%02x' "$((224 | (cp >> 12)))"
    printf -v h1 '%02x' "$((128 | ((cp >> 6) & 63)))"
    printf -v h2 '%02x' "$((128 | (cp & 63)))"
    printf -v ch_u '%b' "\\x${h0}\\x${h1}\\x${h2}"
    MV_STR_CANON="${MV_STR_CANON}${ch_u}"
    MV_STR_PLAIN="${MV_STR_PLAIN}${ch_u}"
  else
    printf -v h0 '%02x' "$((240 | (cp >> 18)))"
    printf -v h1 '%02x' "$((128 | ((cp >> 12) & 63)))"
    printf -v h2 '%02x' "$((128 | ((cp >> 6) & 63)))"
    printf -v h3 '%02x' "$((128 | (cp & 63)))"
    printf -v ch_u '%b' "\\x${h0}\\x${h1}\\x${h2}\\x${h3}"
    MV_STR_CANON="${MV_STR_CANON}${ch_u}"
    MV_STR_PLAIN="${MV_STR_PLAIN}${ch_u}"
  fi
}

mv_parse_string() {
  ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]] || return 1
  MV_POS=$((MV_POS + 1))
  MV_STR_CANON='"'
  MV_STR_PLAIN=""
  MV_STR_LONE=0
  MV_STR_HAS_CTRL=0
  MV_STR_CP_COUNT=0

  local bs=$'\\'
  local rest chunk ascii_prefix ch esc u1 u2 cp b0 lone_esc
  while ((MV_POS < MV_LEN)); do
    rest=${MV_LINE:MV_POS}
    chunk=${rest%%[\"\\]*}
    if ((${#chunk} > 0)); then
      case $chunk in
        *[!\ -~]*)
          ascii_prefix=${chunk%%[!\ -~]*}
          if ((${#ascii_prefix} > 0)); then
            MV_STR_CANON="${MV_STR_CANON}${ascii_prefix}"
            MV_STR_PLAIN="${MV_STR_PLAIN}${ascii_prefix}"
            MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + ${#ascii_prefix}))
            MV_POS=$((MV_POS + ${#ascii_prefix}))
            continue
          fi
          ;;
        *)
          MV_STR_CANON="${MV_STR_CANON}${chunk}"
          MV_STR_PLAIN="${MV_STR_PLAIN}${chunk}"
          MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + ${#chunk}))
          MV_POS=$((MV_POS + ${#chunk}))
          continue
          ;;
      esac
    fi

    ch=${MV_LINE:MV_POS:1}
    if [[ $ch == '"' ]]; then
      MV_STR_CANON="${MV_STR_CANON}\""
      MV_POS=$((MV_POS + 1))
      return 0
    fi
    if [[ $ch == "$bs" ]]; then
      MV_POS=$((MV_POS + 1))
      ((MV_POS < MV_LEN)) || return 1
      esc=${MV_LINE:MV_POS:1}
      case $esc in
        '"') mv_append_canon_cp 34; MV_POS=$((MV_POS + 1)) ;;
        "$bs") mv_append_canon_cp 92; MV_POS=$((MV_POS + 1)) ;;
        '/') mv_append_canon_cp 47; MV_POS=$((MV_POS + 1)) ;;
        b) mv_append_canon_cp 8; MV_POS=$((MV_POS + 1)) ;;
        f) mv_append_canon_cp 12; MV_POS=$((MV_POS + 1)) ;;
        n) mv_append_canon_cp 10; MV_POS=$((MV_POS + 1)) ;;
        r) mv_append_canon_cp 13; MV_POS=$((MV_POS + 1)) ;;
        t) mv_append_canon_cp 9; MV_POS=$((MV_POS + 1)) ;;
        u)
          ((MV_POS + 4 < MV_LEN)) || return 1
          hex4_to_int "${MV_LINE:MV_POS+1:4}" || return 1
          u1=$HEX_VAL
          MV_POS=$((MV_POS + 5))
          if ((u1 >= 55296 && u1 <= 56319)); then
            if ((MV_POS + 5 < MV_LEN)) && [[ ${MV_LINE:MV_POS:2} == '\u' ]]; then
              if hex4_to_int "${MV_LINE:MV_POS+2:4}" && ((HEX_VAL >= 56320 && HEX_VAL <= 57343)); then
                u2=$HEX_VAL
                cp=$((65536 + ((u1 - 55296) << 10) + (u2 - 56320)))
                mv_append_canon_cp "$cp"
                MV_POS=$((MV_POS + 6))
                continue
              fi
            fi
            MV_STR_LONE=1
            printf -v lone_esc '\\u%04x' "$u1"
            MV_STR_CANON="${MV_STR_CANON}${lone_esc}"
            MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + 1))
          elif ((u1 >= 56320 && u1 <= 57343)); then
            MV_STR_LONE=1
            printf -v lone_esc '\\u%04x' "$u1"
            MV_STR_CANON="${MV_STR_CANON}${lone_esc}"
            MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + 1))
          else
            mv_append_canon_cp "$u1"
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
      MV_STR_CANON="${MV_STR_CANON}${ch}"
      MV_STR_PLAIN="${MV_STR_PLAIN}${ch}"
      MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + 1))
      MV_POS=$((MV_POS + 1))
    elif ((b0 <= 223)); then
      MV_STR_CANON="${MV_STR_CANON}${MV_LINE:MV_POS:2}"
      MV_STR_PLAIN="${MV_STR_PLAIN}${MV_LINE:MV_POS:2}"
      MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + 1))
      MV_POS=$((MV_POS + 2))
    elif ((b0 <= 239)); then
      MV_STR_CANON="${MV_STR_CANON}${MV_LINE:MV_POS:3}"
      MV_STR_PLAIN="${MV_STR_PLAIN}${MV_LINE:MV_POS:3}"
      MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + 1))
      MV_POS=$((MV_POS + 3))
    else
      MV_STR_CANON="${MV_STR_CANON}${MV_LINE:MV_POS:4}"
      MV_STR_PLAIN="${MV_STR_PLAIN}${MV_LINE:MV_POS:4}"
      MV_STR_CP_COUNT=$((MV_STR_CP_COUNT + 1))
      MV_POS=$((MV_POS + 4))
    fi
  done
  return 1
}

mv_skip_value() {
  mv_skip_ws
  ((MV_POS < MV_LEN)) || return 1
  local ch=${MV_LINE:MV_POS:1}
  if [[ $ch == '"' ]]; then
    mv_parse_string
    return $?
  fi
  if [[ $ch == '{' || $ch == '[' ]]; then
    local depth=1
    MV_POS=$((MV_POS + 1))
    while ((MV_POS < MV_LEN && depth > 0)); do
      ch=${MV_LINE:MV_POS:1}
      if [[ $ch == '"' ]]; then
        mv_parse_string || return 1
        continue
      elif [[ $ch == '{' || $ch == '[' ]]; then
        depth=$((depth + 1))
      elif [[ $ch == '}' || $ch == ']' ]]; then
        depth=$((depth - 1))
      fi
      MV_POS=$((MV_POS + 1))
    done
    ((depth == 0))
    return $?
  fi
  if [[ ${MV_LINE:MV_POS:4} == "true" || ${MV_LINE:MV_POS:4} == "null" ]]; then
    MV_POS=$((MV_POS + 4))
    return 0
  fi
  if [[ ${MV_LINE:MV_POS:5} == "false" ]]; then
    MV_POS=$((MV_POS + 5))
    return 0
  fi
  if [[ $ch == '-' || $ch == [0-9] ]]; then
    scan_number_at "$MV_LINE" "$MV_POS" || return 1
    MV_POS=$NUM_NEXT
    return 0
  fi
  return 1
}

# Decode hex string into canonical JSON string while strictly validating RFC 3629 UTF-8.
mv_decode_unit_hex() {
  local hex=$1
  local hlen=${#hex}
  ((hlen % 2 == 0)) || return 1
  [[ $hex != *[!0-9A-Fa-f]* ]] || return 1

  local -a b=()
  local i=0
  while ((i < hlen)); do
    b+=("$((16#${hex:i:2}))")
    i=$((i + 2))
  done

  MV_STR_CANON='"'
  MV_STR_PLAIN=""
  MV_STR_LONE=0
  MV_STR_HAS_CTRL=0
  MV_STR_CP_COUNT=0

  local n=${#b[@]} b0 b1 b2 b3 cp
  i=0
  while ((i < n)); do
    b0=${b[i]}
    if ((b0 <= 127)); then
      mv_append_canon_cp "$b0"
      i=$((i + 1))
    elif ((b0 >= 194 && b0 <= 223)); then
      ((i + 1 < n)) || return 1
      b1=${b[i + 1]}
      (((b1 & 192) == 128)) || return 1
      cp=$((((b0 & 31) << 6) | (b1 & 63)))
      mv_append_canon_cp "$cp"
      i=$((i + 2))
    elif ((b0 == 224)); then
      ((i + 2 < n)) || return 1
      b1=${b[i + 1]}; b2=${b[i + 2]}
      ((b1 >= 160 && b1 <= 191 && (b2 & 192) == 128)) || return 1
      cp=$((((b0 & 15) << 12) | ((b1 & 63) << 6) | (b2 & 63)))
      mv_append_canon_cp "$cp"
      i=$((i + 3))
    elif (((b0 >= 225 && b0 <= 236) || b0 == 238 || b0 == 239)); then
      ((i + 2 < n)) || return 1
      b1=${b[i + 1]}; b2=${b[i + 2]}
      (((b1 & 192) == 128 && (b2 & 192) == 128)) || return 1
      cp=$((((b0 & 15) << 12) | ((b1 & 63) << 6) | (b2 & 63)))
      mv_append_canon_cp "$cp"
      i=$((i + 3))
    elif ((b0 == 237)); then
      ((i + 2 < n)) || return 1
      b1=${b[i + 1]}; b2=${b[i + 2]}
      ((b1 >= 128 && b1 <= 159 && (b2 & 192) == 128)) || return 1
      cp=$((((b0 & 15) << 12) | ((b1 & 63) << 6) | (b2 & 63)))
      mv_append_canon_cp "$cp"
      i=$((i + 3))
    elif ((b0 == 240)); then
      ((i + 3 < n)) || return 1
      b1=${b[i + 1]}; b2=${b[i + 2]}; b3=${b[i + 3]}
      ((b1 >= 144 && b1 <= 191 && (b2 & 192) == 128 && (b3 & 192) == 128)) || return 1
      cp=$((((b0 & 7) << 18) | ((b1 & 63) << 12) | ((b2 & 63) << 6) | (b3 & 63)))
      mv_append_canon_cp "$cp"
      i=$((i + 4))
    elif ((b0 >= 241 && b0 <= 243)); then
      ((i + 3 < n)) || return 1
      b1=${b[i + 1]}; b2=${b[i + 2]}; b3=${b[i + 3]}
      (((b1 & 192) == 128 && (b2 & 192) == 128 && (b3 & 192) == 128)) || return 1
      cp=$((((b0 & 7) << 18) | ((b1 & 63) << 12) | ((b2 & 63) << 6) | (b3 & 63)))
      mv_append_canon_cp "$cp"
      i=$((i + 4))
    elif ((b0 == 244)); then
      ((i + 3 < n)) || return 1
      b1=${b[i + 1]}; b2=${b[i + 2]}; b3=${b[i + 3]}
      ((b1 >= 128 && b1 <= 143 && (b2 & 192) == 128 && (b3 & 192) == 128)) || return 1
      cp=$((((b0 & 7) << 18) | ((b1 & 63) << 12) | ((b2 & 63) << 6) | (b3 & 63)))
      mv_append_canon_cp "$cp"
      i=$((i + 4))
    else
      return 1
    fi
  done
  MV_STR_CANON="${MV_STR_CANON}\""
  return 0
}

# Parse JSON array of UTF-16 code units into canonical JSON string; sets MV_CU_ERR on failure.
MV_CU_ERR=""
mv_parse_code_units_array() {
  MV_CU_ERR=""
  mv_skip_ws
  if ((MV_POS >= MV_LEN)) || [[ ${MV_LINE:MV_POS:1} != '[' ]]; then
    mv_skip_value || return 1
    MV_CU_ERR="unpaired_surrogate"
    return 0
  fi
  MV_POS=$((MV_POS + 1))
  local -a cus=()
  local bad=0 ch
  mv_skip_ws
  if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ']' ]]; then
    MV_POS=$((MV_POS + 1))
  else
    while :; do
      mv_skip_ws
      ((MV_POS < MV_LEN)) || return 1
      ch=${MV_LINE:MV_POS:1}
      if [[ $ch == '-' || $ch == [0-9] ]]; then
        scan_number_at "$MV_LINE" "$MV_POS" || return 1
        MV_POS=$NUM_NEXT
        if is_exact_nonneg_int "$NUM_RAW" && ((10#$NUM_RAW <= 65535)); then
          cus+=("$((10#$NUM_RAW))")
        else
          bad=1
        fi
      else
        mv_skip_value || return 1
        bad=1
      fi
      mv_skip_ws
      ((MV_POS < MV_LEN)) || return 1
      ch=${MV_LINE:MV_POS:1}
      if [[ $ch == ',' ]]; then
        MV_POS=$((MV_POS + 1))
      elif [[ $ch == ']' ]]; then
        MV_POS=$((MV_POS + 1))
        break
      else
        return 1
      fi
    done
  fi
  if ((bad == 1)); then
    MV_CU_ERR="unpaired_surrogate"
    return 0
  fi

  MV_STR_CANON='"'
  MV_STR_PLAIN=""
  MV_STR_LONE=0
  MV_STR_HAS_CTRL=0
  MV_STR_CP_COUNT=0

  local n=${#cus[@]} idx=0 cu nxt cp
  while ((idx < n)); do
    cu=${cus[idx]}
    if ((cu >= 55296 && cu <= 56319)); then
      if ((idx + 1 < n)); then
        nxt=${cus[idx + 1]}
        if ((nxt >= 56320 && nxt <= 57343)); then
          cp=$((65536 + ((cu - 55296) << 10) + (nxt - 56320)))
          mv_append_canon_cp "$cp"
          idx=$((idx + 2))
          continue
        fi
      fi
      MV_CU_ERR="unpaired_surrogate"
      return 0
    elif ((cu >= 56320 && cu <= 57343)); then
      MV_CU_ERR="unpaired_surrogate"
      return 0
    else
      mv_append_canon_cp "$cu"
      idx=$((idx + 1))
    fi
  done
  MV_STR_CANON="${MV_STR_CANON}\""
  return 0
}

# Validate relative logical inventory unit coordinate on a Rule 4 canonical JSON string.
is_valid_inventory_unit_canon() {
  local canon=$1
  local inner=${canon#\"}
  inner=${inner%\"}
  [[ -n $inner ]] || return 1
  [[ $inner != /* ]] || return 1
  [[ $inner != */ ]] || return 1
  if [[ $inner == [A-Za-z]:/* || $inner == [A-Za-z]:\\\\* ]]; then
    return 1
  fi
  local rest=$inner seg
  while :; do
    if [[ $rest == */* ]]; then
      seg=${rest%%/*}
      rest=${rest#*/}
    else
      seg=$rest
      rest=""
    fi
    if [[ -z $seg || $seg == "." || $seg == ".." ]]; then
      return 1
    fi
    if [[ -z $rest ]]; then
      break
    fi
  done
  return 0
}

is_hex64_lower_str() {
  local s=$1
  [[ ${#s} -eq 64 && $s != *[!0-9a-f]* ]]
}

extract_receipt_id_from_file() {
  local file_path=$1
  local catalog=$2
  local line rest
  line=$(assess_receipt_vector "verify" "$file_path" "$catalog" "") || return 1
  if [[ $line == *'"receipt_bytes_1":"'* ]]; then
    rest=${line#*'"receipt_bytes_1":"'}
    printf '%s' "${rest%%\"*}"
  fi
}

# Preserve decoded controls & lone surrogates on constrained fields (keys, enums, hex):
# returns MV_STR_PLAIN only when control-free and surrogate-free; otherwise returns MV_STR_CANON
# (which begins with '"' and never aliases any valid ASCII key, enum, or hex token).
MV_EXACT=""
mv_set_exact() {
  if ((MV_STR_HAS_CTRL == 0 && MV_STR_LONE == 0)); then
    MV_EXACT=$MV_STR_PLAIN
  else
    MV_EXACT=$MV_STR_CANON
  fi
}

evaluate_manifest_vector_line() {
  local raw_line=$1
  local corpus_dir=$2
  local catalog=$3

  is_valid_utf8 "$raw_line" || return 1
  MV_LINE=$raw_line
  MV_LEN=${#raw_line}
  MV_POS=0

  local vec_name_c="" has_name=0 has_input=0
  local inv_val="" stab_val=""
  local has_sources_arr=0 has_iu_arr=0 has_entries_arr=0

  local -a src_ok=() src_lone=() src_key_c=() src_kind_c=() src_loc_c=()
  local -a iu_ok=() iu_src_c=() iu_src_lone=() iu_ukind=() iu_u_c=() iu_u_err=()
  local -a e_ok=() e_kind=() e_origin=() e_has_ru=() e_ru_str=() e_ru_c=() e_ru_lone=()
  local -a e_src_str=() e_src_c=() e_src_lone=()
  local -a e_ukind=() e_u_c=() e_u_plain=() e_u_ctrl=() e_u_cpcnt=() e_u_err=()
  local -a e_ustate=() e_copy=() e_code=() e_file=()
  local -a e_id_ok=() e_id_over=() e_id_alg=() e_id_hex=()

  mv_skip_ws
  ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '{' ]] || return 1
  MV_POS=$((MV_POS + 1))

  local top_key in_key obj_key ch
  mv_skip_ws
  if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '}' ]]; then
    MV_POS=$((MV_POS + 1))
  else
    while :; do
      mv_skip_ws
      mv_parse_string || return 1
      mv_set_exact; top_key=$MV_EXACT
      mv_skip_ws
      ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ':' ]] || return 1
      MV_POS=$((MV_POS + 1))
      mv_skip_ws
      if [[ $top_key == "name" ]]; then
        mv_parse_string || return 1
        vec_name_c=$MV_STR_CANON
        has_name=1
      elif [[ $top_key == "input" ]]; then
        ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '{' ]] || return 1
        has_input=1
        MV_POS=$((MV_POS + 1))
        mv_skip_ws
        if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '}' ]]; then
          MV_POS=$((MV_POS + 1))
        else
          while :; do
            mv_skip_ws
            mv_parse_string || return 1
            mv_set_exact; in_key=$MV_EXACT
            mv_skip_ws
            ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ':' ]] || return 1
            MV_POS=$((MV_POS + 1))
            mv_skip_ws
            case $in_key in
              inventory)
                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                  mv_parse_string || return 1
                  mv_set_exact; inv_val=$MV_EXACT
                else
                  mv_skip_value || return 1
                  inv_val=""
                fi
                ;;
              stable)
                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                  mv_parse_string || return 1
                  mv_set_exact; stab_val=$MV_EXACT
                else
                  mv_skip_value || return 1
                  stab_val=""
                fi
                ;;
              sources)
                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '[' ]]; then
                  has_sources_arr=1
                  MV_POS=$((MV_POS + 1))
                  mv_skip_ws
                  if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ']' ]]; then
                    MV_POS=$((MV_POS + 1))
                  else
                    while :; do
                      mv_skip_ws
                      local s_ok=0 s_lone=0 s_key_c="" s_kind_c="" s_loc_c=""
                      local s_key_ok=0 s_kind_ok=0 s_loc_ok=0
                      if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '{' ]]; then
                        s_ok=1
                        MV_POS=$((MV_POS + 1))
                        mv_skip_ws
                        if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '}' ]]; then
                          MV_POS=$((MV_POS + 1))
                        else
                          while :; do
                            mv_skip_ws
                            mv_parse_string || return 1
                            mv_set_exact; obj_key=$MV_EXACT
                            mv_skip_ws
                            ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ':' ]] || return 1
                            MV_POS=$((MV_POS + 1))
                            mv_skip_ws
                            if [[ $obj_key == "key" || $obj_key == "kind" || $obj_key == "location" ]]; then
                              if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                mv_parse_string || return 1
                                if ((MV_STR_LONE == 1)); then s_lone=1; fi
                                if ((MV_STR_CP_COUNT > 0)); then
                                  if [[ $obj_key == "key" ]]; then s_key_c=$MV_STR_CANON; s_key_ok=1
                                  elif [[ $obj_key == "kind" ]]; then s_kind_c=$MV_STR_CANON; s_kind_ok=1
                                  else s_loc_c=$MV_STR_CANON; s_loc_ok=1
                                  fi
                                fi
                              else
                                mv_skip_value || return 1
                              fi
                            else
                              mv_skip_value || return 1
                            fi
                            mv_skip_ws
                            ((MV_POS < MV_LEN)) || return 1
                            ch=${MV_LINE:MV_POS:1}
                            if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
                            elif [[ $ch == '}' ]]; then MV_POS=$((MV_POS + 1)); break
                            else return 1
                            fi
                          done
                        fi
                      else
                        mv_skip_value || return 1
                      fi
                      if ((s_ok == 1 && s_key_ok == 1 && s_kind_ok == 1 && s_loc_ok == 1)); then
                        src_ok+=(1)
                      else
                        src_ok+=(0)
                      fi
                      src_lone+=("$s_lone")
                      src_key_c+=("$s_key_c")
                      src_kind_c+=("$s_kind_c")
                      src_loc_c+=("$s_loc_c")
                      mv_skip_ws
                      ((MV_POS < MV_LEN)) || return 1
                      ch=${MV_LINE:MV_POS:1}
                      if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
                      elif [[ $ch == ']' ]]; then MV_POS=$((MV_POS + 1)); break
                      else return 1
                      fi
                    done
                  fi
                else
                  mv_skip_value || return 1
                fi
                ;;
              inventory_units)
                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '[' ]]; then
                  has_iu_arr=1
                  MV_POS=$((MV_POS + 1))
                  mv_skip_ws
                  if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ']' ]]; then
                    MV_POS=$((MV_POS + 1))
                  else
                    while :; do
                      mv_skip_ws
                      local i_ok=0 i_src_c="" i_src_str=0 i_src_lone=0
                      local i_ukind="none" i_u_c="" i_u_err=""
                      if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '{' ]]; then
                        i_ok=1
                        MV_POS=$((MV_POS + 1))
                        mv_skip_ws
                        if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '}' ]]; then
                          MV_POS=$((MV_POS + 1))
                        else
                          while :; do
                            mv_skip_ws
                            mv_parse_string || return 1
                            mv_set_exact; obj_key=$MV_EXACT
                            mv_skip_ws
                            ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ':' ]] || return 1
                            MV_POS=$((MV_POS + 1))
                            mv_skip_ws
                            case $obj_key in
                              source)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1
                                  i_src_str=1
                                  i_src_c=$MV_STR_CANON
                                  i_src_lone=$MV_STR_LONE
                                else
                                  mv_skip_value || return 1
                                fi
                                ;;
                              unit_hex)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1
                                  mv_set_exact
                                  i_ukind="hex"
                                  if mv_decode_unit_hex "$MV_EXACT"; then
                                    i_u_c=$MV_STR_CANON
                                    i_u_err=""
                                  else
                                    i_u_err="unit_not_utf8"
                                  fi
                                else
                                  mv_skip_value || return 1
                                  i_ukind="other"
                                fi
                                ;;
                              unit_code_units)
                                i_ukind="cu"
                                mv_parse_code_units_array || return 1
                                if [[ -n $MV_CU_ERR ]]; then
                                  i_u_err=$MV_CU_ERR
                                else
                                  i_u_c=$MV_STR_CANON
                                  i_u_err=""
                                fi
                                ;;
                              unit)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1
                                  if [[ $i_ukind == "none" ]]; then
                                    i_ukind="str"
                                    i_u_c=$MV_STR_CANON
                                    if ((MV_STR_LONE == 1)); then i_u_err="unpaired_surrogate"; fi
                                  fi
                                else
                                  mv_skip_value || return 1
                                  if [[ $i_ukind == "none" ]]; then i_ukind="other"; fi
                                fi
                                ;;
                              *)
                                mv_skip_value || return 1
                                ;;
                            esac
                            mv_skip_ws
                            ((MV_POS < MV_LEN)) || return 1
                            ch=${MV_LINE:MV_POS:1}
                            if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
                            elif [[ $ch == '}' ]]; then MV_POS=$((MV_POS + 1)); break
                            else return 1
                            fi
                          done
                        fi
                      else
                        mv_skip_value || return 1
                      fi
                      if ((i_ok == 1 && i_src_str == 1)); then iu_ok+=(1); else iu_ok+=(0); fi
                      iu_src_c+=("$i_src_c")
                      iu_src_lone+=("$i_src_lone")
                      iu_ukind+=("$i_ukind")
                      iu_u_c+=("$i_u_c")
                      iu_u_err+=("$i_u_err")
                      mv_skip_ws
                      ((MV_POS < MV_LEN)) || return 1
                      ch=${MV_LINE:MV_POS:1}
                      if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
                      elif [[ $ch == ']' ]]; then MV_POS=$((MV_POS + 1)); break
                      else return 1
                      fi
                    done
                  fi
                else
                  mv_skip_value || return 1
                fi
                ;;
              entries)
                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '[' ]]; then
                  has_entries_arr=1
                  MV_POS=$((MV_POS + 1))
                  mv_skip_ws
                  if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ']' ]]; then
                    MV_POS=$((MV_POS + 1))
                  else
                    while :; do
                      mv_skip_ws
                      local en_ok=0 en_kind="" en_origin="inventory"
                      local en_has_ru=0 en_ru_str=0 en_ru_c="" en_ru_lone=0
                      local en_src_str=0 en_src_c="" en_src_lone=0
                      local en_ukind="none" en_u_c="" en_u_plain="" en_u_ctrl=0 en_u_cpcnt=0 en_u_err=""
                      local en_ustate="" en_copy="" en_code="" en_file=""
                      local en_id_ok=0 en_id_over="" en_id_alg="" en_id_hex=""
                      if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '{' ]]; then
                        en_ok=1
                        MV_POS=$((MV_POS + 1))
                        mv_skip_ws
                        if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '}' ]]; then
                          MV_POS=$((MV_POS + 1))
                        else
                          while :; do
                            mv_skip_ws
                            mv_parse_string || return 1
                            mv_set_exact; obj_key=$MV_EXACT
                            mv_skip_ws
                            ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ':' ]] || return 1
                            MV_POS=$((MV_POS + 1))
                            mv_skip_ws
                            case $obj_key in
                              kind)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1; mv_set_exact; en_kind=$MV_EXACT
                                else
                                  mv_skip_value || return 1; en_kind=""
                                fi
                                ;;
                              origin)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1; mv_set_exact; en_origin=$MV_EXACT
                                else
                                  mv_skip_value || return 1; en_origin=""
                                fi
                                ;;
                              receipt_unit)
                                en_has_ru=1
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1
                                  if ((MV_STR_CP_COUNT > 0)); then en_ru_str=1; fi
                                  en_ru_c=$MV_STR_CANON
                                  en_ru_lone=$MV_STR_LONE
                                else
                                  mv_skip_value || return 1
                                fi
                                ;;
                              source)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1
                                  en_src_str=1; en_src_c=$MV_STR_CANON; en_src_lone=$MV_STR_LONE
                                else
                                  mv_skip_value || return 1
                                fi
                                ;;
                              unit_hex)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1
                                  mv_set_exact
                                  en_ukind="hex"
                                  if mv_decode_unit_hex "$MV_EXACT"; then
                                    en_u_c=$MV_STR_CANON; en_u_plain=$MV_STR_PLAIN
                                    en_u_ctrl=$MV_STR_HAS_CTRL; en_u_cpcnt=$MV_STR_CP_COUNT
                                    en_u_err=""
                                  else
                                    en_u_err="unit_not_utf8"
                                  fi
                                else
                                  mv_skip_value || return 1; en_ukind="other"
                                fi
                                ;;
                              unit_code_units)
                                en_ukind="cu"
                                mv_parse_code_units_array || return 1
                                if [[ -n $MV_CU_ERR ]]; then
                                  en_u_err=$MV_CU_ERR
                                else
                                  en_u_c=$MV_STR_CANON; en_u_plain=$MV_STR_PLAIN
                                  en_u_ctrl=$MV_STR_HAS_CTRL; en_u_cpcnt=$MV_STR_CP_COUNT
                                  en_u_err=""
                                fi
                                ;;
                              unit)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1
                                  if [[ $en_ukind == "none" ]]; then
                                    en_ukind="str"
                                    en_u_c=$MV_STR_CANON; en_u_plain=$MV_STR_PLAIN
                                    en_u_ctrl=$MV_STR_HAS_CTRL; en_u_cpcnt=$MV_STR_CP_COUNT
                                    if ((MV_STR_LONE == 1)); then en_u_err="unpaired_surrogate"; fi
                                  fi
                                else
                                  mv_skip_value || return 1
                                  if [[ $en_ukind == "none" ]]; then en_ukind="other"; fi
                                fi
                                ;;
                              unit_state)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1; mv_set_exact; en_ustate=$MV_EXACT
                                else
                                  mv_skip_value || return 1
                                fi
                                ;;
                              copy)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1; mv_set_exact; en_copy=$MV_EXACT
                                else
                                  mv_skip_value || return 1
                                fi
                                ;;
                              code)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1; mv_set_exact; en_code=$MV_EXACT
                                else
                                  mv_skip_value || return 1
                                fi
                                ;;
                              file)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                  mv_parse_string || return 1
                                  if ((MV_STR_HAS_CTRL == 0 && MV_STR_LONE == 0)); then
                                    en_file=$MV_STR_PLAIN
                                  fi
                                else
                                  mv_skip_value || return 1
                                fi
                                ;;
                              id)
                                if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '{' ]]; then
                                  en_id_ok=1
                                  MV_POS=$((MV_POS + 1))
                                  mv_skip_ws
                                  if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '}' ]]; then
                                    MV_POS=$((MV_POS + 1))
                                  else
                                    local id_key
                                    while :; do
                                      mv_skip_ws
                                      mv_parse_string || return 1
                                      mv_set_exact; id_key=$MV_EXACT
                                      mv_skip_ws
                                      ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == ':' ]] || return 1
                                      MV_POS=$((MV_POS + 1))
                                      mv_skip_ws
                                      if [[ $id_key == "over" || $id_key == "alg" || $id_key == "hex" ]]; then
                                        if ((MV_POS < MV_LEN)) && [[ ${MV_LINE:MV_POS:1} == '"' ]]; then
                                          mv_parse_string || return 1
                                          mv_set_exact
                                          if [[ $id_key == "over" ]]; then en_id_over=$MV_EXACT
                                          elif [[ $id_key == "alg" ]]; then en_id_alg=$MV_EXACT
                                          else en_id_hex=$MV_EXACT
                                          fi
                                        else
                                          mv_skip_value || return 1
                                        fi
                                      else
                                        mv_skip_value || return 1
                                      fi
                                      mv_skip_ws
                                      ((MV_POS < MV_LEN)) || return 1
                                      ch=${MV_LINE:MV_POS:1}
                                      if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
                                      elif [[ $ch == '}' ]]; then MV_POS=$((MV_POS + 1)); break
                                      else return 1
                                      fi
                                    done
                                  fi
                                else
                                  mv_skip_value || return 1
                                fi
                                ;;
                              *)
                                mv_skip_value || return 1
                                ;;
                            esac
                            mv_skip_ws
                            ((MV_POS < MV_LEN)) || return 1
                            ch=${MV_LINE:MV_POS:1}
                            if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
                            elif [[ $ch == '}' ]]; then MV_POS=$((MV_POS + 1)); break
                            else return 1
                            fi
                          done
                        fi
                      else
                        mv_skip_value || return 1
                      fi
                      e_ok+=("$en_ok"); e_kind+=("$en_kind"); e_origin+=("$en_origin")
                      e_has_ru+=("$en_has_ru"); e_ru_str+=("$en_ru_str"); e_ru_c+=("$en_ru_c"); e_ru_lone+=("$en_ru_lone")
                      e_src_str+=("$en_src_str"); e_src_c+=("$en_src_c"); e_src_lone+=("$en_src_lone")
                      e_ukind+=("$en_ukind"); e_u_c+=("$en_u_c"); e_u_plain+=("$en_u_plain")
                      e_u_ctrl+=("$en_u_ctrl"); e_u_cpcnt+=("$en_u_cpcnt"); e_u_err+=("$en_u_err")
                      e_ustate+=("$en_ustate"); e_copy+=("$en_copy"); e_code+=("$en_code"); e_file+=("$en_file")
                      e_id_ok+=("$en_id_ok"); e_id_over+=("$en_id_over"); e_id_alg+=("$en_id_alg"); e_id_hex+=("$en_id_hex")
                      mv_skip_ws
                      ((MV_POS < MV_LEN)) || return 1
                      ch=${MV_LINE:MV_POS:1}
                      if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
                      elif [[ $ch == ']' ]]; then MV_POS=$((MV_POS + 1)); break
                      else return 1
                      fi
                    done
                  fi
                else
                  mv_skip_value || return 1
                fi
                ;;
              *)
                mv_skip_value || return 1
                ;;
            esac
            mv_skip_ws
            ((MV_POS < MV_LEN)) || return 1
            ch=${MV_LINE:MV_POS:1}
            if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
            elif [[ $ch == '}' ]]; then MV_POS=$((MV_POS + 1)); break
            else return 1
            fi
          done
        fi
      else
        mv_skip_value || return 1
      fi
      mv_skip_ws
      ((MV_POS < MV_LEN)) || return 1
      ch=${MV_LINE:MV_POS:1}
      if [[ $ch == ',' ]]; then MV_POS=$((MV_POS + 1))
      elif [[ $ch == '}' ]]; then MV_POS=$((MV_POS + 1)); break
      else return 1
      fi
    done
  fi

  ((has_name == 1 && has_input == 1)) || return 1

  # Derive each named receipt's live digest and sidecar outcome. Resolution is independent of reuse.
  local has_receipt_id=0 receipt_id="" i=0
  local n_entries=${#e_ok[@]}
  local file_digest_map=$'\n'
  local sidecar_outcome_map=$'\n'
  local named_unframed=0
  while ((i < n_entries)); do
    if [[ -n ${e_file[i]} ]]; then
      has_receipt_id=1
      observe_named_receipt "${corpus_dir}/${e_file[i]}" "$catalog" || return 1
      if [[ -n $OBS_DIGEST ]]; then
        file_digest_map="${file_digest_map}${e_file[i]}"$'\t'"${OBS_DIGEST}"$'\n'
        if [[ -z $receipt_id ]]; then receipt_id=$OBS_DIGEST; fi
      else
        named_unframed=1
      fi
      if ((e_src_str[i] == 1)); then
        sidecar_outcome_map="${sidecar_outcome_map}${e_src_c[i]} ${e_u_c[i]}"$'\t'"${OBS_SIDECAR}"$'\n'
      fi
    fi
    i=$((i + 1))
  done
  if ((named_unframed == 1)); then
    emit_manifest_refused "$vec_name_c" "invalid_commitment" "$has_receipt_id" "$receipt_id"
    return 0
  fi

  # Validate top-level enums and non-empty unique sources (Table 8).
  local n_sources=${#src_ok[@]}
  if ((has_sources_arr == 0 || n_sources == 0)); then
    emit_manifest_refused "$vec_name_c" "empty_sources" "$has_receipt_id" "$receipt_id"
    return 0
  fi
  if [[ $inv_val != "established" && $inv_val != "unknown" ]]; then
    emit_manifest_refused "$vec_name_c" "invalid_inventory" "$has_receipt_id" "$receipt_id"
    return 0
  fi
  if [[ $stab_val != "stable" && $stab_val != "unstable" && $stab_val != "unknown" ]]; then
    emit_manifest_refused "$vec_name_c" "invalid_stable" "$has_receipt_id" "$receipt_id"
    return 0
  fi

  local nl=$'\n'
  local seen_sources=$nl
  local -a encoded_sources=()
  i=0
  while ((i < n_sources)); do
    if ((src_ok[i] == 0)); then
      emit_manifest_refused "$vec_name_c" "invalid_source" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    if ((src_lone[i] == 1)); then
      emit_manifest_refused "$vec_name_c" "unpaired_surrogate" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    if [[ $seen_sources == *"${nl}${src_key_c[i]}${nl}"* ]]; then
      emit_manifest_refused "$vec_name_c" "duplicate_source_key" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    seen_sources="${seen_sources}${src_key_c[i]}${nl}"
    encoded_sources+=("{\"key\":${src_key_c[i]},\"kind\":${src_kind_c[i]},\"location\":${src_loc_c[i]}}")
    i=$((i + 1))
  done

  if ((has_iu_arr == 0)); then
    emit_manifest_refused "$vec_name_c" "invalid_inventory" "$has_receipt_id" "$receipt_id"
    return 0
  fi

  local expected_inv_set=$nl
  local -a expected_inv_list=()
  local n_iu=${#iu_ok[@]} pair_key
  i=0
  while ((i < n_iu)); do
    if ((iu_ok[i] == 0 || iu_src_lone[i] == 1)) || [[ $seen_sources != *"${nl}${iu_src_c[i]}${nl}"* ]]; then
      emit_manifest_refused "$vec_name_c" "invalid_inventory_unit" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    if [[ -n ${iu_u_err[i]} ]]; then
      emit_manifest_refused "$vec_name_c" "${iu_u_err[i]}" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    if [[ ${iu_ukind[i]} == "none" || ${iu_ukind[i]} == "other" ]]; then
      emit_manifest_refused "$vec_name_c" "invalid_inventory_unit" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    if ! is_valid_inventory_unit_canon "${iu_u_c[i]}"; then
      emit_manifest_refused "$vec_name_c" "invalid_inventory_unit" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    pair_key="${iu_src_c[i]} ${iu_u_c[i]}"
    if [[ $expected_inv_set != *"${nl}${pair_key}${nl}"* ]]; then
      expected_inv_set="${expected_inv_set}${pair_key}${nl}"
      expected_inv_list+=("$pair_key")
    fi
    i=$((i + 1))
  done

  if ((has_entries_arr == 0)); then
    emit_manifest_refused "$vec_name_c" "invalid_defect" "$has_receipt_id" "$receipt_id"
    return 0
  fi

  local covered_inv_set=$nl
  local receipt_pairs_set=$nl
  local seen_sidecars_set=$nl
  local -a sidecar_refs=()
  local -a encoded_entries=()
  local origin kind dedup_key

  i=0
  while ((i < n_entries)); do
    if ((e_ok[i] == 0)); then
      emit_manifest_refused "$vec_name_c" "invalid_defect" "$has_receipt_id" "$receipt_id"
      return 0
    fi
    origin=${e_origin[i]}
    kind=${e_kind[i]}
    if [[ $origin != "inventory" && $origin != "sidecar" ]]; then
      emit_manifest_refused "$vec_name_c" "invalid_origin" "$has_receipt_id" "$receipt_id"
      return 0
    fi

    if [[ $origin == "inventory" ]]; then
      if ((e_has_ru[i] == 1)); then
        emit_manifest_refused "$vec_name_c" "inventory_entry_forbids_receipt_unit" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if ((e_src_str[i] == 0 || e_src_lone[i] == 1)) || [[ $seen_sources != *"${nl}${e_src_c[i]}${nl}"* ]]; then
        emit_manifest_refused "$vec_name_c" "invalid_defect" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ -n ${e_u_err[i]} ]]; then
        emit_manifest_refused "$vec_name_c" "${e_u_err[i]}" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ ${e_ukind[i]} == "none" || ${e_ukind[i]} == "other" ]]; then
        emit_manifest_refused "$vec_name_c" "invalid_unit" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if ! is_valid_inventory_unit_canon "${e_u_c[i]}"; then
        emit_manifest_refused "$vec_name_c" "invalid_inventory_unit" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      pair_key="${e_src_c[i]} ${e_u_c[i]}"
      if [[ $expected_inv_set != *"${nl}${pair_key}${nl}"* ]]; then
        emit_manifest_refused "$vec_name_c" "unlisted_inventory_unit" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ $covered_inv_set != *"${nl}${pair_key}${nl}"* ]]; then
        covered_inv_set="${covered_inv_set}${pair_key}${nl}"
      fi

      if [[ $kind == "receipt" ]]; then
        if ((e_id_ok[i] == 0)) || [[ ${e_id_over[i]} != "receipt-bytes/1" || ${e_id_alg[i]} != "sha256" ]] || ! is_hex64_lower_str "${e_id_hex[i]}"; then
          emit_manifest_refused "$vec_name_c" "invalid_commitment" "$has_receipt_id" "$receipt_id"
          return 0
        fi
        if [[ $receipt_pairs_set != *"${nl}${pair_key}${nl}"* ]]; then
          receipt_pairs_set="${receipt_pairs_set}${pair_key}${nl}"
        fi
        local receipt_hex=${e_id_hex[i]}
        if [[ -n ${e_file[i]} ]]; then
          local digest_line=${file_digest_map#*$'\n'"${e_file[i]}"$'\t'}
          if [[ $digest_line == "$file_digest_map" ]]; then
            emit_manifest_refused "$vec_name_c" "invalid_commitment" "$has_receipt_id" "$receipt_id"
            return 0
          fi
          receipt_hex=${digest_line%%$'\n'*}
        fi
        encoded_entries+=("{\"kind\":\"receipt\",\"source\":${e_src_c[i]},\"unit\":${e_u_c[i]},\"id\":{\"over\":\"receipt-bytes/1\",\"alg\":\"sha256\",\"hex\":\"${receipt_hex}\"}}")
      elif [[ $kind == "artifact" ]]; then
        if [[ ${e_copy[i]} != "incomplete" && ${e_copy[i]} != "segment" && ${e_copy[i]} != "projected" ]]; then
          emit_manifest_refused "$vec_name_c" "invalid_artifact" "$has_receipt_id" "$receipt_id"
          return 0
        fi
        if ((e_id_ok[i] == 0)) || [[ ${e_id_over[i]} != "artifact-bytes/1" || ${e_id_alg[i]} != "sha256" ]] || ! is_hex64_lower_str "${e_id_hex[i]}"; then
          emit_manifest_refused "$vec_name_c" "invalid_artifact" "$has_receipt_id" "$receipt_id"
          return 0
        fi
        encoded_entries+=("{\"kind\":\"artifact\",\"source\":${e_src_c[i]},\"unit\":${e_u_c[i]},\"copy\":\"${e_copy[i]}\",\"id\":{\"over\":\"artifact-bytes/1\",\"alg\":\"sha256\",\"hex\":\"${e_id_hex[i]}\"}}")
      elif [[ $kind == "defect" ]]; then
        if [[ ${e_code[i]} != "unavailable" && ${e_code[i]} != "invalid" ]]; then
          emit_manifest_refused "$vec_name_c" "invalid_defect" "$has_receipt_id" "$receipt_id"
          return 0
        fi
        encoded_entries+=("{\"kind\":\"defect\",\"source\":${e_src_c[i]},\"unit\":${e_u_c[i]},\"code\":\"${e_code[i]}\"}")
      else
        emit_manifest_refused "$vec_name_c" "invalid_defect" "$has_receipt_id" "$receipt_id"
        return 0
      fi
    else
      # Sidecar defect entry (origin == "sidecar").
      # A resolved sidecar does not enter the manifest (contracts Table 3).
      local observed_sidecar=""
      local sidecar_code=${e_code[i]}
      local outcome_line=${sidecar_outcome_map#*$'\n'"${e_src_c[i]} ${e_ru_c[i]}"$'\t'}
      if [[ $outcome_line != "$sidecar_outcome_map" ]]; then
        observed_sidecar=${outcome_line%%$'\n'*}
      fi
      if [[ $observed_sidecar == "resolved" ]]; then
        i=$((i + 1))
        continue
      fi
      if [[ $observed_sidecar == "path_missing" ]]; then
        emit_manifest_refused "$vec_name_c" "sidecar_path_missing" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ $observed_sidecar == "path_empty" ]]; then
        emit_manifest_refused "$vec_name_c" "sidecar_path_empty" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ $observed_sidecar == "path_not_string" ]]; then
        emit_manifest_refused "$vec_name_c" "sidecar_path_not_string" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ $observed_sidecar == "path_escapes" ]]; then
        emit_manifest_refused "$vec_name_c" "sidecar_path_escapes" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ $observed_sidecar == "unavailable" || $observed_sidecar == "invalid" ]]; then
        sidecar_code=$observed_sidecar
      fi
      if [[ $kind != "defect" ]] || ((e_src_str[i] == 0 || e_src_lone[i] == 1)) || [[ $seen_sources != *"${nl}${e_src_c[i]}${nl}"* ]]; then
        emit_manifest_refused "$vec_name_c" "invalid_sidecar_defect" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if ((e_ru_str[i] == 0)) || [[ $sidecar_code != "unavailable" && $sidecar_code != "invalid" ]]; then
        emit_manifest_refused "$vec_name_c" "invalid_sidecar_defect" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if ((e_ru_lone[i] == 1)); then
        emit_manifest_refused "$vec_name_c" "unpaired_surrogate" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ ${e_ustate[i]} == "missing" ]] || [[ ${e_ukind[i]} == "none" && ${e_ustate[i]} != "not_string" ]]; then
        emit_manifest_refused "$vec_name_c" "sidecar_path_missing" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ ${e_ustate[i]} == "not_string" || ${e_ukind[i]} == "other" ]]; then
        emit_manifest_refused "$vec_name_c" "sidecar_path_not_string" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ -n ${e_u_err[i]} ]]; then
        emit_manifest_refused "$vec_name_c" "${e_u_err[i]}" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if [[ ${e_ustate[i]} == "empty" ]] || ((e_u_cpcnt[i] == 0)); then
        emit_manifest_refused "$vec_name_c" "sidecar_path_empty" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      if ! is_valid_relative_sidecar_path "${e_u_plain[i]}" "${e_u_ctrl[i]}" "${e_u_cpcnt[i]}"; then
        emit_manifest_refused "$vec_name_c" "sidecar_path_escapes" "$has_receipt_id" "$receipt_id"
        return 0
      fi
      sidecar_refs+=("${e_src_c[i]} ${e_ru_c[i]}")
      dedup_key="${e_src_c[i]} ${e_ru_c[i]} ${e_u_c[i]} ${sidecar_code}"
      if [[ $seen_sidecars_set == *"${nl}${dedup_key}${nl}"* ]]; then
        i=$((i + 1))
        continue
      fi
      seen_sidecars_set="${seen_sidecars_set}${dedup_key}${nl}"
      encoded_entries+=("{\"kind\":\"defect\",\"source\":${e_src_c[i]},\"receipt_unit\":${e_ru_c[i]},\"unit\":${e_u_c[i]},\"code\":\"${sidecar_code}\"}")
    fi

    i=$((i + 1))
  done

  # Every listed inventory unit must be covered by at least one inventory entry.
  local item
  for item in ${expected_inv_list[@]+"${expected_inv_list[@]}"}; do
    if [[ $covered_inv_set != *"${nl}${item}${nl}"* ]]; then
      emit_manifest_refused "$vec_name_c" "inventory_unit_unopened" "$has_receipt_id" "$receipt_id"
      return 0
    fi
  done

  # Every sidecar defect must reference a receipt entry present in this manifest.
  for item in ${sidecar_refs[@]+"${sidecar_refs[@]}"}; do
    if [[ $receipt_pairs_set != *"${nl}${item}${nl}"* ]]; then
      emit_manifest_refused "$vec_name_c" "unknown_sidecar_receipt" "$has_receipt_id" "$receipt_id"
      return 0
    fi
  done

  emit_manifest_built "$vec_name_c" "\"${inv_val}\"" "\"${stab_val}\"" "$has_receipt_id" "$receipt_id" "${#encoded_sources[@]}" \
    ${encoded_sources[@]+"${encoded_sources[@]}"} \
    ${encoded_entries[@]+"${encoded_entries[@]}"}
}

run_manifests() {
  local corpus_dir=$1
  local catalog=${2:-default}
  local vec_file="${corpus_dir}/manifest-vectors.jsonl"
  local cur_line
  while IFS= read -r cur_line || [[ -n $cur_line ]]; do
    [[ -n $cur_line ]] || continue
    evaluate_manifest_vector_line "$cur_line" "$corpus_dir" "$catalog" || return 1
  done < "$vec_file"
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
    run_manifests "$corpus_dir" "$catalog"
  fi
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
  main "$@"
fi
