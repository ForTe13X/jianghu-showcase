# Optional offline Klein4B front-end

This is a separate visual-candidate tool. The existing procedural-stage manifest
checker still rejects model components; its schema and guarantees are unchanged.
No weights, backend environment, game assets or runtime registration are shipped.
The original tool code uses this directory's MIT licence. Model/backend/input
rights remain separate.

## Fixed initial profile

The sole supported weight identity is the official Apache2 distilled
[`black-forest-labs/FLUX.2-klein-4B`@`e7b7dc27f91deacad38e78976d1f2b499d76a294`](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B/tree/e7b7dc27f91deacad38e78976d1f2b499d76a294).
Its20 selected Diffusers files total15,980,151,320B, including the bundled Qwen3
encoder/tokenizer, VAE, model card and [actual Apache2 licence](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B/raw/e7b7dc27f91deacad38e78976d1f2b499d76a294/LICENSE.md).
The duplicate top-level single-file checkpoint and marketing JPGs are excluded.
`--print-model-manifest` prints the exact declaration/pins; that output alone does
not verify files, license clearance, installation or execution.

Initial backend: Python3.12 with an explicit patch-version manifest;
Torch2.8.0+cu128, Diffusers0.37.0, Transformers4.56.1, Accelerate1.12.0,
Safetensors0.6.2, huggingface-hub0.36.0, Tokenizers0.22.1, Pillow11.3.0 and
NumPy2.2.6. These versions support `Flux2KleinPipeline`, `Qwen3ForCausalLM`,
`Qwen2TokenizerFast` and `AutoencoderKLFlux2`. The official
[Diffusers pipeline](https://github.com/huggingface/diffusers/blob/v0.37.0/src/diffusers/pipelines/flux2/pipeline_flux2_klein.py)
accepts one reference image; this tool deliberately limits each run to one output.
Use explicit4steps/guidance1, BF16 and model CPU offload. Base4B's50steps/guidance4,
9B weights, LoRAs, quantized substitutions and alternate backends are rejected.

Install optional dependencies in a new environment, outside the repository. The
[official PyTorch cu128 index](https://pytorch.org/get-started/previous-versions/#v280)
provides `torch==2.8.0`; then the sibling `requirements-klein4b.txt` pins the other
core packages. Resolve/download wheels, record their individual hashes and make a
complete transitive `Name==Version --hash=sha256:...` lock before installation.
The frontend validates that caller-supplied lock and checks actual core versions
before generation; it does not install or download anything.

Keep Qwen3's original Apache2 licence/card, BFL's bundled-model licence and
[explicit Apache autoencoder statement](https://github.com/black-forest-labs/flux2/tree/50fe5162777813d869182b139e83b10743caef15#autoencoder)
with production provenance. Preserve Python wheel licences/notices. The CUDA
PyTorch wheel has NVIDIA runtime/third-party terms; Apache model permission does
not turn every runtime component into MIT/Apache. The tool checks declared terms
and hashes, not legal authority or every third-party licence.

## Explicit documents and roots

Three pinned JSON documents are required. JSON duplicate keys, NaN, unknown
fields, path aliases and content changes are rejected.

1. Model manifest: exactly the canonical `--print-model-manifest` document. File
   paths are relative to `--model-root`, which must contain exactly those20 files.
2. Backend manifest:

   ```json
   {"schema_version":1,"kind":"klein4b_diffusers_backend","python":"3.12.14",
    "packages":{"torch":"2.8.0+cu128","diffusers":"0.37.0","transformers":"4.56.1",
      "accelerate":"1.12.0","safetensors":"0.6.2","huggingface-hub":"0.36.0",
      "tokenizers":"0.22.1","Pillow":"11.3.0","numpy":"2.2.6"},
    "wheel_lock":{"path":"wheels.lock","sha256":"REPLACE_WITH_ACTUAL_SHA256","bytes":0}}
   ```

   Replace example pins/bytes with real facts. The lock is relative to this
   manifest's directory and is rechecked after the operation.
3. Request config:

   ```json
   {"schema_version":1,"kind":"klein4b_image_request","purpose":"visual_reference_candidate",
    "mode":"reference","width":1024,"height":640,"seed":20261020,
    "prompt":"Refine existing materials and shading; preserve camera, silhouette, openings, props and layout.",
    "reference":{"path":"owned_front.png","sha256":"REPLACE_WITH_ACTUAL_SHA256","bytes":0},
    "num_inference_steps":4,"guidance_scale":1.0}
   ```

   Reference paths are relative to `--input-root`; text mode uses `reference:null`.
   Inputs are RGB/opaqueRGBA8 PNG. The1024×640 example preserves1280×800's8:5 aspect.
   Mismatched aspect, square cropping and stretch are rejected. Preflight checks
   IHDR/CRC only. Generation fully decodes with Pillow, rejects transparent RGBA,
   converts to RGB and proportionally resizes with LANCZOS, retaining that prepared
   copy. No original input is saved over.

All roots must exist. `--cache-root` must be separate from input/model roots in
both directions; outputs must also be separate and use a fresh simple run ID.
All HF/Torch/CUDA/Triton/Inductor/module/temp caches are directed below the
explicit cache root before ML import. The caller owns GPU scheduling, process
deadlines and confirmed closure. Run with `-B` to suppress Python bytecode writes.

```text
python -B -m tools.asset_prep.klein_frontend --phase preflight --config REQUEST.json --config-sha256 SHA --model-manifest MODEL.json --model-manifest-sha256 SHA --backend-manifest BACKEND.json --backend-manifest-sha256 SHA --input-root INPUTS --model-root SNAPSHOT --cache-root CACHE --out-root CANDIDATES --run-id preflight01
```

`preflight` uses only the Python standard library and loads no ML model. For real
generation, use a fresh run ID, `--phase generate`, and a pinned
`--gpu-authorization FILE --gpu-authorization-sha256 SHA` containing:

```json
{"schema_version":1,"purpose":"offline_klein4b_candidate","model_revision":"e7b7dc27f91deacad38e78976d1f2b499d76a294","exclusive_gpu":true}
```

This is the caller's explicit scheduling declaration, not automatic proof that
other processes closed. The initial pilot requires18,000MiB free CUDA memory.
Model loading is `local_files_only=True`; offline HF/Transformers flags are set.
There is no paid service, prompt-upsample API or implicit fallback download.

## Evidence limits

`PREFLIGHT_ONLY_NO_MODEL_LOAD` means manifests/files/aspect/output gates passed;
it does not mean complete image decoding, installed imports, inference or quality.
`GENERATED_VISUAL_CANDIDATE_NOT_ADMITTED` records one ordinary image, input hashes,
preprocessing, seed/parameters, wall times and process-local PyTorch allocation
peaks. It does not prove whole-GPU peak, cross-backend pixel determinism, geometry,
UV/PBR correctness, calibrated multi-view consistency, final art, runtime
admission, or process closure. All inputs are rechecked; failures/partial outputs
are retained in the fresh output. Never register these images into the game as a
side effect of generation.

Offline gate tests:

```text
python -B -m unittest tools.tests.test_asset_klein_frontend -v
```

These tests use synthetic files/headers and official metadata declarations. They
do not create fake weights, mock a GPU-success receipt, run inference or download
anything. The isolated machine-specific prototype and any actual generation
results must be recorded separately from repository-code qualification.
