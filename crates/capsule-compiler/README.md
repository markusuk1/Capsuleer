<!-- trace: BRN-0025 REQ-0024 ARC-0009 IMP-0007 BRN-0007 BRN-0010 BRN-0011 BRN-0012 BRN-0013 BRN-0015 BRN-0016 BRN-0019 BRN-0021 BRN-0027 BRN-0030 BRN-0038 REQ-0007 REQ-0010 REQ-0011 REQ-0012 REQ-0014 -->
# Capsule compiler: incomplete S3 spike

**S3 has not passed.** This implementation does not establish that Rust agrees
with `validate.mjs`. Keep the JavaScript checker as the authority and return this
ticket to implementation before accepting the compiler architecture.

The schema baseline is commit `6fb1701435ec7f34b8a65631bfacb1e0b7eb3e4e`.
No schema or reference-validator fixes were made in this attempt.

## What is implemented

`cargo run --offline -p capsule-compiler --bin capc -- check` reads the schema
index, schemas, catalogue, themes and shared valid-example world from
`capsuleer-schemas/`. Additional JSON files can follow `check`; `--schemas DIR`
selects another schema directory. It reads files only and starts no child process.

The parse phase reads all input documents and reports every parse failure before
stopping. The schema phase checks every parsed document against the installed
schema set. It implements the reference checker's JSON Schema keyword subset,
including references, alternatives, closed objects, nested arrays and constraints.
Unsupported schema keywords and regex syntax are refused explicitly. Regular
expressions use a native subset covering the installed schema patterns; this is
not a general JavaScript regex implementation.

Each refusal is one JSON line containing `phase`, `code`, `capsule`, `path`,
`message`, `fix` and `nearest`. Document-level diagnostics can have an empty
capsule id. Nested capsule schema failures retain that capsule's id. Later phases
are listed on stderr. Refusals exit with status 1; command usage errors use 2.

## What remains

Resolve, types, logic and text have **not** been ported. This includes catalogue
and capsule references, change-set revision and trial-world checks, typed values
and units, effective op signatures, wires and flow, timing and effect budgets,
menus and keymaps, package and migration rules, and text-key resolution.
Suggested fixes are generic and nearest-name suggestions are not implemented.
The checker emits `C_PHASE_UNIMPLEMENTED` after successful schema checking and
never accepts a world. Treat that code as a compiler limitation, not a defect in
the submitted world. There is no runtime, generated image or generated type code.

Semantic ambiguities have not been assessed by a completed native port. Rules
landing after the baseline commit also need to be reviewed before parity can be
claimed. No behavior was invented to replace an unported semantic rule.

## Verification and the remaining disagreement

Run `cargo test --offline` from the repository root. The differential integration
test invokes Node for the reference checker and the native `capc` binary for each
corpus entry, stopping at the first differing verdict. Reference execution is
confined to the test harness. Child processes are hidden on Windows. The harness
does not write fixtures or consult expected-refusal strings to decide a verdict.

Valid examples are tested in their shared world, with the selected file replaced
once rather than duplicated. Refused examples are each added to that shared
world independently, as in `validate.mjs`. `--corpus-entry FILE` is the compiler
option used by the harness for that replacement.

Observed result: **one disagreement before the fail-fast stop**, on
`valid/bar-left.json`. JavaScript accepts; Rust refuses at resolve with
`C_PHASE_UNIMPLEMENTED`. The rest of the differential corpus was not reached;
the total disagreement count is unknown. The required zero-disagreement result
has not been demonstrated.

The four native unit tests passed, including native structural validation of the
shipped valid documents. `cargo build --offline` passed. Those results verify the
schema foundation only; `cargo test --offline` fails on the differential test.
