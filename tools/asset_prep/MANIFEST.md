# Procedural asset stage1: manifest gates

This module is a small offline record checker. It never invokes the producer,
Blender, Godot, a codec, a provider, a model, Git or network code. The camera planner and future Blender adapter are separate tools.

## What PASS means

`PASS_OFFLINE_MANIFEST_GATES_ONLY` means named real files matched exact SHA256 /
byte pins, a closed schema and explicit pinned **human review declarations**.
It is not commercial/legal clearance, an interpretation of a licence, proof of
reviewer authority, proof that the component inventory is complete, a rendered
camera set, image quality or Godot admission. An SPDX label alone cannot pass.
The actual evidence text must be reviewed by the owner before real use.

The stage supports one authored input, one producer, one JSON configuration and
zero planned or one-or-more closed outputs. All outputs belong to that one
input/producer/config record. There is no DAG, dependency runner or inference
adapter. A candidate may reconstruct art while retaining the originals and
authored interaction identity through the separate source contract.

## Closed manifest grammar

Top-level keys are exactly:

```text
schema_version: 1
stage: "procedural_asset_stage1"
asset_id: lowercase identifier [a-z][a-z0-9_]{0,63}
phase: "planned" | "closed"
input_role: "authored_source"
input: FilePin
producer: FilePin
config: FilePin
outputs: [FilePin, ...]
input_terms: ReviewDeclaration
code_terms: ReviewDeclaration
model_components: []
```

- FilePin is exactly `{path, sha256, bytes}`. Paths are slash-separated,
  relative to the operator-supplied root; absolute/parent aliases and
  symlink/reparse inputs are rejected. SHA256 is lowercase64 hex, bytes is a
  nonnegative integer (not a JSON boolean). Primary file paths must be distinct.
- `planned` requires `outputs: []`; it does not prove any output exists or was produced.
  `closed` requires actual pinned output files. It does not prove their format,
  camera accuracy, rendering origin, fit or visual quality.
- Configuration must be a UTF-8 JSON object. Camera projection/schema and
  numerical validity belong to the camera planner, not this checker.
- `model_components` must be the empty list. Any declared model, checkpoint,
  LoRA, decoder or inherited weight is rejected in this procedural stage, even
  if its entry claims MIT. There is no filename/extension guessing; inventory
  completeness remains the owner's source-review responsibility.
- A concept-reference input role is rejected. The checker does not inspect
  images or detect a concept falsely labelled as authored geometry. Keep that
  provenance distinction in the actual input review; concept pixels are not
  promoted by a manifest.

ReviewDeclaration has exactly:

```text
status: "reviewed_explicit_permission"
basis: "owner_authorship" | "license_review" | "written_permission"
subjects: [exact subject SHA256, ...]
evidence: FilePin
reviewed_by: nonempty string
note: nonempty string
commercial_operation: true
commercial_derivatives: true
```

`input_terms.subjects` binds only the exact input hash. `code_terms.subjects`
binds exactly the producer and config hashes. Each declaration references a
separate nonempty UTF-8 evidence file. It may be an owner-authorship review,
reviewed licence plus applicability statement, or written permission. The
module reads/pins it; it does not derive legal conclusions from its contents.
Unknown/rejected rights, missing evidence, false permission fields and reviews
covering a different component fail. Wrapper code terms cannot substitute for
input terms. This does not infer permission for future model weights.

## Invocation / root-owned integration

Definitions are inert. Public API:

```python
facts = validate_manifest(manifest_path, exact_manifest_sha256, allowed_root)
```

It raises `ManifestError` on invalid records; filesystem failures can also raise
`OSError`. Inputs are hashed again at closure. The API writes nothing.

```powershell
python -B -m tools.asset_prep.asset_manifest --manifest E:/.../manifest.json `
  --manifest-sha256 <actual64hex> --root E:/Jianghu
```

The CLI prints detached JSON and returns0 on pass,2 on validation/filesystem
failure. Optional `--report <fresh_file>` requires an existing parent within the
supplied root and creates exclusively; it never overwrites an input/report.
No directories, assets or source files are automatically created by the checker.

The pure Python camera planner can pin an authored bbox/source record and
config, then produce a new **planned-camera JSON**. Closing a manifest over that
JSON proves bytes only. The fixed perspective four-view matrices and shared
normalization are not evidence that Blender rendered four views. A later actual
render adapter and calibrated image checks remain separate.

## Detached tests and synthetic fixture

Tests generate deliberately synthetic files in an owned TemporaryDirectory.
Their declarations grant no real asset/software/model rights. The fixture
producer raises if executed, so a successful check cannot depend on running it.
Do not reuse its evidence or approval fields for a real asset.

```powershell
python -B -m unittest -v tools.tests.test_asset_manifest
```

Set `JIANGHU_ASSET_TEST_TMP` to an existing directory to place temporary test
files there; otherwise Python uses the platform temporary directory. Tests
create and clean only their owned children. They cover planned versus real closed outputs, changed bytes,
unknown rights, wrong permission scope, model rejection despite MIT claims,
missing/changed evidence, closed keys, reference-role rejection, path escapes,
duplicate primary files/JSON keys, nonfinite JSON, boolean byte counts and fresh
report non-overwrite. These are pure Python checks, not runtime/asset validation.

An earlier external draft's fixture-reset failure is retained separately at
[its original record](E:/Jianghu/tools/pixelartistry_permissive_stage1_20261019/UNIT_TEST_INITIAL_FAILURE_V1.json).
The integrated tests generate fresh fixtures and retain every negative check.
