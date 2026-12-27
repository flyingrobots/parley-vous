# OG-48 · Writer's channels (T11e)

Hand-written fixtures for the writer's half of OG-48 owned by `flyingrobots/parley-vous#578`
(RFC 0001 task T11e, gate row F15), derived directly from `docs/rfc/0001-contracts.md`
(`parley-vous.receipt.retention`, B9, C4, and the channel disclosure rule):

> A retention record is written only to channels on which every one of its subjects could itself
> be disclosed, and never to the shared stream unless each subject could be. Where that does not
> hold for a channel, no retention record goes to that channel in any form, names or counts.

`cases.jsonl` covers:

- `og48-naming-allowed-acting-receipt`: naming retention record written to the acting run's
  receipt when every subject is disclosable on that channel -> allowed.
- `og48-naming-denied-shared-stream`: naming retention record targeting the shared stream when a
  subject is not disclosable on the shared stream -> denied.
- `og48-counts-only-denied-shared-stream`: counts-only retention record targeting the shared
  stream when a subject is not disclosable on the shared stream -> denied (counts-only narrows
  custody claims; it does not widen where a record may go).
- `og48-counts-only-denied-acting-receipt`: counts-only retention record when a policy forbids
  disclosing a subject even on the acting run's receipt -> denied; deletion is not witnessed and
  not performed.
- `og48-mixed-subjects-one-disallowed`: naming retention record where one subject is disclosable
  and another is not -> denied (every subject must be disclosable on the channel).
- `og48-shared-stream-all-disclosable`: naming retention record targeting the shared stream when
  every subject is explicitly disclosable on the shared stream -> allowed.

The deferred reader's half of OG-48 (`conformance/og/OG-48/reader/`) is out of scope for T11e.
