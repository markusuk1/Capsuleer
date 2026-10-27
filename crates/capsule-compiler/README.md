<!-- trace: BRN-0025 REQ-0024 ARC-0009 IMP-0007 BRN-0007 BRN-0010 BRN-0011 BRN-0012 BRN-0013 BRN-0015 BRN-0016 BRN-0019 BRN-0021 BRN-0027 BRN-0030 BRN-0038 REQ-0007 REQ-0010 REQ-0011 REQ-0012 REQ-0014 -->
# Capsule compiler: S3 stage one

This stage ports parse and schema checking. Resolve, types, logic and text remain
for later tickets. Full S3 parity and acceptance of ARC-0009 still depend on those
stages; `validate.mjs` remains the complete checker.

The verified schema baseline is `006b4ba7509456b7d9740d1523c3f89bb5be1c52`.
The differential harness also prints a SHA-256 of the reference source, schemas,
catalogue and corpus bytes, so local schema edits are visible in its evidence.
The verified digest is
`9f190a615f1a23f58291890e43acb8582d60d7049a88b3ba7b3b4da42e4a469b`.

## Ported checks and command

Run from the repository root:

```text
cargo run --offline -p capsule-compiler --bin capc -- check [FILE.json ...]
```

The command reads the schema index and installed schemas, catalogue, themes and
shared valid-example world from `capsuleer-schemas/`. Extra documents are added
to that input set. `--schemas DIR` selects another schema directory;
`--world-revision N` accepts the reference command's non-negative safe-integer
range, with revision semantics deferred to resolve. The test harness uses
`--corpus-entry FILE` to replace a selected valid example once in its baseline.

Parse gathers all JSON/read failures across the inputs and schema set, including
the index. Any parse failure stops schema checking. Schema checking visits every
parsed document and gathers independent failures within each entry. It checks
the index, declared document tags, references and the reference checker's JSON
Schema keyword subset: types, const/enum, object and array constraints, numeric
and string bounds, patterns and alternatives. Reusable definition schemas do not
become world document types merely because their URI resembles a document tag.

Ordinary JSON equality preserves every object field, ignores object key order,
keeps array order and uses JavaScript's numeric equality for `1`, `1.0`,
`1e0` and signed zero. Value-type descriptor defaulting belongs to later phases.
The native regex subset covers the installed schema patterns; unsupported
keywords or regex syntax are refused explicitly. This is not a general
ECMAScript regex engine. Parser and schema parity are established for the
recorded corpus and supplemental probes.

Each refusal is one JSON line with `phase`, a stable `code`, `capsule`, `path`,
`message`, `fix` and `nearest`. Document-level errors can have an empty capsule
id; nested capsule errors retain their id and field path. Fix text is generic
and nearest-name suggestions await resolve. Refusals exit with status 1;
argument errors use 2. The command writes no files and starts no child processes.

**A world cannot pass yet.** After both ported phases pass, the command emits
`C_PHASE_UNIMPLEMENTED` at resolve and exits 1. It reports skipped later phases
on stderr. This limitation is distinct from a schema refusal.

## Differential results and regressions

`cargo test --offline` runs five native unit tests and the differential
integration test. Node executes the reference checker only in the test harness.
It compares parse and schema verdicts separately; it does not treat a semantic
refusal as a schema refusal or require an unported world to pass.

Final corpus result: **320 agreements in parse, 320 in schema, zero
disagreements**, covering all 42 valid and 278 refused examples. A refused
example can pass schema checking when its problem belongs to a later phase.
Supplemental probes give eight parse agreements and five schema agreements;
three skip schema after a parse failure. They verify malformed JSON, closed
document tags, phase cutoffs, all failing entries, capsule IDs and paths,
deterministic diagnostics, and CLI argument refusals.

The corpus checks are batched through the real command because parse and schema
checks have no cross-document dependencies. The harness validates the baseline,
attributes diagnostics to each input and separately checks schema verdicts for
inputs that parsed. It never consults `expect.json` to decide a verdict.
Temporary probes use a fresh system temporary directory, removed afterwards.
Child processes are hidden on Windows.

Findings fixed in Rust:

- The differential's abstract-document probe found that
  `capsuleer/value-types@1` was accepted by deriving a schema URI. The checker
  now selects schemas by their declared document tag.
- A focused unit regression found that serde_json's representation distinguished
  `1` from `1.0` in const/enum checks and nested uniqueness. Recursive
  JavaScript-compatible numeric equality fixes those checks.

No reference-validator or schema fixes were needed. No loosely specified rule
was found in the ported corpus; semantic questions remain for their own stages.

## Remaining work

Resolve still needs catalogue/capsule references and trial-world revision checks.
Types needs stored values, units and effective op signatures. Logic needs wires,
flow, cycles and run budgets. Text needs reference collection and resolution.
Those phases must reach corpus parity before the complete compiler can accept a
world or replace JavaScript. Runtime execution, saving changes, images and type
generation are outside this stage.
