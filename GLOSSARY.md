# Parley-vous

Parley-vous is an output protocol for command-line programs: what a program writes, where, and what a reader may conclude from it. The specification is the product; every library is one conforming implementation of it.

## The protocol

**Parley-vous**: The protocol defined by the specification in `spec/`. It is also the name its packages are to be published under: the TypeScript package is named `parley-vous` but not yet published, and the Python and Rust packages will take the name when they exist. _Avoid_: Parley (the name before the one-time reinvention)

**Specification**: The normative document that defines the protocol. Libraries conform to it; they never define it. _Avoid_: the docs, the standard

**Conforming program**: A program whose output meets every requirement of the specification. _Avoid_: compliant tool, Parley tool

**Writer**: Whatever emits a conforming program's output. The specification uses the word for the program itself ("a contract failure of the writer"); in this repository it also names the libraries a program emits through. Say which one you mean when it matters. _Avoid_: emitter

**Reader**: An implementation that consumes what writers left behind and answers questions over it. _Avoid_: parser, consumer (when the implementation is meant)

**Tooling**: The repository's own scripts, which emit structured lines but make no claim to the protocol. _Avoid_: calling the doctor or the release checker a writer

## Runs and identity

**Run**: One execution of a conforming program: from its bootstrap line to its end event, or, for a startup failure, a single diagnostic line and nothing else. _Avoid_: invocation, execution (as nouns for the protocol concept)

**Run id**: The identifier unique to one run.

**Inv**: The content-addressed identifier of the question a run answered: the same program, arguments and input bytes give the same inv. It is optional, its derivation is defined by each tool, and a run whose declared input could not be read carries none. _Avoid_: invocation id, cache key

**Session**: A working period spanning runs, supplied by the caller and never invented by the program.

**Line**: One JSON object on one stream, carrying the envelope. _Avoid_: message (when one emitted line is meant), log line

**Envelope**: The fields every line carries: `event`, `t`, `seq`, `run` and `_schema`.

**Event**: One occurrence in a run, identified by its run id and sequence number; one event can have a copy on several streams.

**Bootstrap line**: The first line of every run that starts, which names where its receipt is.

**End event**: The line that closes a run that started, and states its exit status. _Avoid_: terminal line, footer

**Startup failure**: A run that cannot reach its bootstrap line, and so writes one diagnostic line and no receipt. A failure while writing the bootstrap line is not one: that run has a receipt, which closes with an end event carrying status 4.

**Quarantined line**: A complete line on stderr that is not a JSON object, or an unterminated fragment at the end of any stream, kept and reported but never treated as evidence of anything beyond its existence. A non-JSON line on stdout is not quarantined: it is a contract failure of the writer.

## Receipts

**Receipt**: The file every run that starts writes, holding its full record: arguments, interpretation, input digests, reasoning and a copy of every result, error and warning. It is what the producer reports it did, not a proof. _Avoid_: log, trace, audit file

**Receipt head**: The first line of a receipt.

**Sidecar**: A file that holds one receipt record too large to keep inline.

**Bundle**: A receipt and its sidecars, which are copied and retained together.

**Retention**: The removal of a tool's own receipts under the policy it states, by count, age or total size. A receipt that is still incomplete is spared until it has gone unmodified for a day.

**Declared input**: A file, tree or stdin a program states it reads, whose bytes enter its inv.

**Declared effects**: A program's own claim about what it reads, writes and whether it uses the network. It is a claim, not a permission.

**Declared secret**: A value a program states is sensitive, which is redacted wherever it would leave the process.

**Redaction**: The replacement of a declared secret's value with `[redacted]` before a line leaves the process. The specification makes one exception, the static schema document a schema line publishes; any further exemption a writer library applies is that library's rule, not the protocol's. _Avoid_: masking, scrubbing (as the protocol term)

**Discovery**: A run that describes the program itself, its commands and its schemas, instead of doing its work.

## History and reading

**History stream**: The shared, opt-in stream onto which runs copy their lines, across tools and sessions.

**Projection**: A copy of a run on the history stream that a transform changed from the receipt copy, and that says so.

**Read**: A query over receipts or history; it is itself a recorded run. _Avoid_: lookup, search

**Lens**: The observer, purpose and window that produced a read's answer, carried with that answer.

**Content digest**: The hash of a stated set of bytes, which establishes their identity and nothing more.

**Result digest**: A hash a result carries over its meaning, excluding times and identifiers, so that "did anything change?" is one comparison.

**Read digest**: The bounded answer a read returns: the records it names and what it left out. Flagged ambiguity: the specification says "digest" for all three of these. Say which one.

## Versions and schemas

**Schema pair**: The `(id, version)` that identifies the one schema a line validates against. _Avoid_: schema name, schema id (when the version matters)

**Draft schema version**: A schema version recorded under `Unreleased` that may still change and that no stable release may carry.

**Released schema version**: A schema version frozen as a snapshot, which never changes again.

**Spec version**, **schema version**, **package version**: Three numbers that move independently: when the protocol changes, when one message changes, and when a library's code changes. _Avoid_: "the version" without saying which

## Architecture

**Core**: The one implementation of every protocol rule, written once and shared by every language. _Avoid_: engine, runtime, the library

**Port**: An interface the core declares for what it needs from outside it, such as files, streams, the clock or the environment. Used in the hexagonal-architecture sense only. _Avoid_: using "port" for translating code into another language; say **rewrite**

**Adapter**: The code in one language that implements the core's ports and gives that language its own API. _Avoid_: binding, wrapper, port

**Rewrite**: A second implementation of the protocol's rules in another language. The architecture exists to avoid them. _Avoid_: port
