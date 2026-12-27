# syntax=docker/dockerfile:1.7@sha256:a57df69d0ea827fb7266491f2813635de6f17269be881f696fbfdf2d83dda33e
#
# Generates Parley-vous's JSON Schemas and its Rust, TypeScript and Python message types from the SDL
# (spec §4.4), and the bridge's payload schemas and types from the bridge SDL (ADR 0001), hermetically.
# The SDLs are the source; this image is the only thing that turns them into the files under
# schemas/, the bundle and the three modules under generated/, and the bridge's under bridge/.
#
# The one step that uses the network is the install of the generators: `wesley-cli` from the
# crates.io registry at exactly the version package.json `config` names (`wesley`), with
# `--locked`; `wesley-parley-vous` built from the in-workspace crate `crates/wesley-parley-vous`
# with `--locked` against the workspace `Cargo.lock` (context `repo`); and the two
# pure-Python wheels that render the Python module (`wesleyParleyVousPy`, `wesleyPython`), each
# downloaded from PyPI at the version `config` names and refused unless its SHA-256, written below,
# matches. A wheel is a zip of Python source: it is unpacked, never installed, so no installer runs.
# The loop is inside a `&&` chain, where `set -e` does not apply, so each command ends `|| exit 1`. Every step
# after it runs with --network=none, as an ordinary user, and reads only the SDL. The one base image
# (used by both stages, so the binaries meet the C library they were linked against) and the
# BuildKit frontend named on the first line are pinned by digest, so nothing the build starts from
# floats; the crates are fixed by `--locked` and the exact versions/lockfile.
# scripts/generate-entry.test.ts holds this file to those properties.
#
# Build it through `bun run generate` (scripts/generate.ts), which passes the versions, the
# repository root as the named context `repo`, the SDL's directory as the named context `spec`,
# and the released snapshots as the named context `released` (the snapshots the release checker's
# baseline holds, copied out of git, never the candidate's own; an empty directory when the
# baseline holds none):
#
#   docker build -f spec/generate/Dockerfile --build-context repo=. --build-context spec=spec \
#     --build-context released=DIR --build-arg WESLEY=... --build-arg WESLEY_PARLEY_VOUS=... --target out --output type=local,dest=DIR spec/generate

# rust:1 on Debian bookworm, 1.100.0.
FROM rust@sha256:75d26c23c24cc6ea1cdabf0714a6bff8fd7bf3248716043fd7ae86dac7f41b94 AS fetch
ARG WESLEY
ARG WESLEY_PARLEY_VOUS
ARG WESLEY_PARLEY_VOUS_PY
ARG WESLEY_PYTHON
SHELL ["/bin/bash", "-eu", "-o", "pipefail", "-c"]
RUN --network=none test -n "${WESLEY}" && test -n "${WESLEY_PARLEY_VOUS}" && test -n "${WESLEY_PARLEY_VOUS_PY}" && test -n "${WESLEY_PYTHON}"
COPY --from=repo Cargo.toml Cargo.lock /src/
COPY --from=repo crates /src/crates
COPY --from=repo examples/hello/rust /src/examples/hello/rust
# Refuse a mismatch between package.json config.wesleyParleyVous and the workspace crate version.
RUN --network=none python3 -c 'import re, sys; want, path = sys.argv[1], sys.argv[2]; text = open(path, encoding="utf-8").read(); sec = re.search(r"(?ms)^\[package\]\s*\n(.*?)(?=^\[|\Z)", text); m = sec and re.search(r"(?m)^version\s*=\s*\"([^\"]+)\"", sec.group(1)); got = m.group(1) if m else ""; sys.exit(0 if got == want else f"WESLEY_PARLEY_VOUS ({want}) does not match {path} ({got})")' "${WESLEY_PARLEY_VOUS}" /src/crates/wesley-parley-vous/Cargo.toml
# The network is used here and nowhere below.
RUN cargo install wesley-cli --locked --version "=${WESLEY}" --root /opt/generators \
 && cargo install --path /src/crates/wesley-parley-vous --locked --root /opt/generators \
 && mkdir -p /opt/pygen \
 && for wheel in "wesley-parley-vous wesley_parley_vous-${WESLEY_PARLEY_VOUS_PY}-py3-none-any.whl 04a94c37421db2313f0700aba6189adc68ea6240f59371b859c20e1661097480" \
                 "wesley-python wesley_python-${WESLEY_PYTHON}-py3-none-any.whl eb2f180c54b2ba91054e6c8f26de83a7436f0c614bb7f9182a74717013258d7d"; do \
      set -- ${wheel}; \
      curl --fail --silent --show-error --location --output "/tmp/$2" "https://files.pythonhosted.org/packages/py3/${2:0:1}/$1/$2" || exit 1; \
      echo "$3  /tmp/$2" | sha256sum --check --strict - || exit 1; \
      python3 -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])' "/tmp/$2" /opt/pygen || exit 1; \
    done

# The same base image, so the binaries meet the C library they were linked against.
FROM rust@sha256:75d26c23c24cc6ea1cdabf0714a6bff8fd7bf3248716043fd7ae86dac7f41b94 AS generate
SHELL ["/bin/bash", "-eu", "-o", "pipefail", "-c"]
COPY --from=fetch /opt/generators/bin/wesley /opt/generators/bin/wesley-parley-vous /usr/local/bin/
COPY --from=fetch /opt/pygen /opt/pygen
RUN --network=none useradd --create-home --uid 10001 generate && mkdir /work && chown generate /work
USER generate
WORKDIR /work
COPY --from=spec --chown=generate parley-vous.graphql spec/parley-vous.graphql
# The bridge SDL (ADR 0001, Decision 1; flyingrobots/parley-vous#330): the payloads that cross the
# bridge and are not protocol, lowered on their own below.
COPY --from=spec --chown=generate parley-vous-bridge.graphql spec/parley-vous-bridge.graphql
# The released snapshots the BASELINE holds (schemas/released/<id>/<version>.schema.json, spec §4.6), for the version
# check below; empty before the first release.
COPY --from=released --chown=generate . released
# Hermetic from here: no network. The SDL is lowered to Wesley's IR once, and wesley-parley-vous
# renders that IR into one schema per message and, beside them, the bundle (packaging: it has no root
# $id and is not a schema identity), and into the Rust module of the message types
# (flyingrobots/parley-vous#123), which the core includes, the TypeScript module and, through the
# model the same binary prints, the Python module of TypedDicts (flyingrobots/parley-vous#310).
# The Python renderer runs from the unpacked wheels on PYTHONPATH, with no bytecode written.
# Then it checks every message's version against the released snapshots (spec §4.5,
# flyingrobots/parley-vous#122): a released version must be its snapshot, and an unreleased one must
# be bumped as far as its change needs over the latest release. A failure fails the build, naming the
# message. The rules are the generator's own; nothing here restates them.
# Last, the bridge SDL is lowered to an IR of its own (one lowering per SDL: Wesley keeps only the
# last of several --schema flags, flyingrobots/wesley#846) and rendered into one JSON Schema per
# payload (no $id, no bundle) and the Rust, TypeScript and Python payload types, the Python module
# from the bridge's own model.
# The step first proves it is offline: its only network interface is loopback.
RUN --network=none test "$(ls /sys/class/net)" = lo \
 && mkdir -p out/schemas out/generated out/bridge/schemas \
 && wesley schema lower --schema spec/parley-vous.graphql --json > ir.json \
 && wesley-parley-vous json-schema --ir ir.json --out out/schemas --bundle out/generated/parley-vous.schema.json \
 && wesley-parley-vous rust --ir ir.json --out out/generated/messages.rs \
 && wesley-parley-vous typescript --ir ir.json --out out/generated/messages.ts \
 && wesley-parley-vous model --ir ir.json > model.json \
 && PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=/opt/pygen python3 -m wesley_parley_vous python --model model.json --out out/generated/messages.py \
 && wesley-parley-vous versions --ir ir.json --released released \
 && wesley schema lower --schema spec/parley-vous-bridge.graphql --json > bridge-ir.json \
 && wesley-parley-vous json-schema --ir bridge-ir.json --out out/bridge/schemas \
 && wesley-parley-vous rust --ir bridge-ir.json --out out/bridge/payloads.rs \
 && wesley-parley-vous typescript --ir bridge-ir.json --out out/bridge/payloads.ts \
 && wesley-parley-vous model --ir bridge-ir.json > bridge-model.json \
 && PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=/opt/pygen python3 -m wesley_parley_vous python --model bridge-model.json --out out/bridge/payloads.py

FROM scratch AS out
COPY --from=generate /work/out/ /
