"""Optional offline Klein4B visual candidates; MIT code, separate model terms.

Preflight and document/file checks use only the standard library. GPU generation
is explicit and caller-supervised; it never registers game assets or creates PBR.
"""
from pathlib import Path, PurePosixPath
import argparse
import hashlib
import importlib.metadata
import json
import os
import platform
import re
import stat
import struct
import time
import zlib

MODEL_ID = 'black-forest-labs/FLUX.2-klein-4B'
MODEL_REVISION = 'e7b7dc27f91deacad38e78976d1f2b499d76a294'
PACKAGES = {'torch': '2.8.0+cu128', 'diffusers': '0.37.0', 'transformers': '4.56.1',
            'accelerate': '1.12.0', 'safetensors': '0.6.2', 'huggingface-hub': '0.36.0',
            'tokenizers': '0.22.1', 'Pillow': '11.3.0', 'numpy': '2.2.6'}
COMPONENT_LICENSES = {name: 'Apache-2.0' for name in ('transformer', 'text_encoder', 'tokenizer', 'vae')}
OFFICIAL_FILES = {
    'LICENSE.md': ('ca02bc51900ab07789d1b70283329e7137f5af98f5161c23a1c81fc38a4af1fe', 9584),
    'README.md': ('bd447051cf2db4bf67b992e563d89c35ebf1123f009c063361a222ab14e1c4f7', 9991),
    'model_index.json': ('51a76cb1cf3ed37423a1128c79c22faee8e6fbe7f5aaeb737f0a258930dbaac0', 446),
    'scheduler/scheduler_config.json': ('067afb012cef64553a763447d1efd93daeffcc0123ca7e25b09f8de20b90762e', 486),
    'text_encoder/config.json': ('214b4c29a0d975e9fddf9994a5673f22cb2c4c5750352f9227c2c3251ebeab40', 1536),
    'text_encoder/generation_config.json': ('4347b1aeed2b2b78bc059920a0b7f5fec71482e1344952b76d7665d638d71f13', 214),
    'text_encoder/model-00001-of-00002.safetensors': ('8c0506e7f4936fa7e26183a4fd8da4e2bdbc5990ba64ae441f965d51228f36ea', 4967215360),
    'text_encoder/model-00002-of-00002.safetensors': ('82f2bd839378541b0557bfabaf37c7d3d637071fdcb73302dedd7cf61162ce07', 3077766632),
    'text_encoder/model.safetensors.index.json': ('06b3d5319b6d76d1a4a2433419180016cfd54ed62d086a5e6567a809f8c82634', 32855),
    'tokenizer/added_tokens.json': ('c0284b582e14987fbd3d5a2cb2bd139084371ed9acbae488829a1c900833c680', 707),
    'tokenizer/chat_template.jinja': ('a55ee1b1660128b7098723e0abcd92caa0788061051c62d51cbe87d9cf1974d8', 4168),
    'tokenizer/merges.txt': ('8831e4f1a044471340f7c0a83d7bd71306a5b867e95fd870f74d0c5308a904d5', 1671853),
    'tokenizer/special_tokens_map.json': ('76862e765266b85aa9459767e33cbaf13970f327a0e88d1c65846c2ddd3a1ecd', 613),
    'tokenizer/tokenizer.json': ('aeb13307a71acd8fe81861d94ad54ab689df773318809eed3cbe794b4492dae4', 11422654),
    'tokenizer/tokenizer_config.json': ('443bfa629eb16387a12edbf92a76f6a6f10b2af3b53d87ba1550adfcf45f7fa0', 5404),
    'tokenizer/vocab.json': ('ca10d7e9fb3ed18575dd1e277a2579c16d108e32f27439684afa0e10b1440910', 2776833),
    'transformer/config.json': ('09733c74a3da6d17dd0a0472a091a8950c7c6935889c32c16cc800ede05029de', 541),
    'transformer/diffusion_pytorch_model.safetensors': ('9f29f9edcfdae452a653ffb51a534ca4decd389952c225724ff3b94042612a6e', 7751109744),
    'vae/config.json': ('0d6dfb69ae95a5e2ac9836284bbb63d8b38ce67b25ba2dff380752b2a10ab948', 821),
    'vae/diffusion_pytorch_model.safetensors': ('ca70d2202afe6415bdbcb8793ba8cd99fd159cfe6192381504d6c4d3036e0f04', 168120878),
}


class FrontendError(ValueError):
    pass


def need(condition, message):
    if not condition:
        raise FrontendError(message)


def _pairs(items):
    result = {}
    for key, value in items:
        need(key not in result, 'duplicate JSON key: ' + key)
        result[key] = value
    return result


def decode(data):
    def nonfinite(value):
        raise FrontendError('nonfinite JSON value: ' + value)
    try:
        return json.loads(data.decode('utf-8'), object_pairs_hook=_pairs, parse_constant=nonfinite)
    except (UnicodeError, json.JSONDecodeError) as error:
        raise FrontendError('invalid UTF8 JSON') from error


def shape(value, keys, where):
    need(type(value) is dict and set(value) == set(keys), where + ': unexpected fields')


def directory(path):
    path = Path(path).absolute()
    need(path.is_dir(), 'existing directory required: ' + str(path))
    info = path.lstat()
    need(not stat.S_ISLNK(info.st_mode) and not getattr(info, 'st_file_attributes', 0) & 0x400,
         'directory cannot be a symlink/reparse alias')
    return path.resolve()


def relative_path(value):
    need(type(value) is str and value and '\\' not in value, 'POSIX relative path required')
    path = PurePosixPath(value)
    need(not path.is_absolute() and not re.match(r'^[A-Za-z]:', value) and
         all(part not in {'', '.', '..'} for part in value.split('/')), 'path escapes/aliases root')
    return Path(*path.parts)


def file_pin(path, root):
    root = directory(root)
    path = Path(path).absolute()
    need(path.is_relative_to(root), 'file outside declared root')
    cursor = root
    for part in path.relative_to(root).parts:
        need(part not in {'.', '..'}, 'file parent alias')
        cursor /= part
        info = cursor.lstat()
        need(not stat.S_ISLNK(info.st_mode) and not getattr(info, 'st_file_attributes', 0) & 0x400,
             'file symlink/reparse alias')
    need(path.is_file(), 'ordinary file required')
    before, digest = path.stat(), hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(4 * 1024 * 1024), b''):
            digest.update(block)
    after = path.stat()
    need((before.st_size, before.st_mtime_ns, before.st_ino) ==
         (after.st_size, after.st_mtime_ns, after.st_ino), 'file changed while hashing')
    return {'path': path.relative_to(root).as_posix(), 'sha256': digest.hexdigest(), 'bytes': after.st_size}


def check_file(row, root):
    shape(row, ('path', 'sha256', 'bytes'), 'file pin')
    path = directory(root) / relative_path(row['path'])
    need(type(row['bytes']) is int and row['bytes'] >= 0, 'invalid file bytes')
    need(type(row['sha256']) is str and re.fullmatch('[0-9a-f]{64}', row['sha256']), 'SHA256 pin required')
    need(file_pin(path, root) == row, 'file content pin differs: ' + row['path'])
    return path


def load_document(path, sha):
    path = Path(path).absolute()
    actual = file_pin(path, path.parent)
    need(actual['sha256'] == sha, 'document SHA256 differs')
    return decode(path.read_bytes()), {'absolute_path': str(path), **actual}


def model_document():
    return {'schema_version': 1, 'kind': 'klein4b_snapshot', 'repository': MODEL_ID,
            'revision': MODEL_REVISION, 'license': 'Apache-2.0',
            'component_licenses': dict(COMPONENT_LICENSES),
            'files': [{'path': name, 'sha256': sha, 'bytes': size}
                      for name, (sha, size) in sorted(OFFICIAL_FILES.items())]}


def validate_model_document(doc):
    need(type(doc) is dict and type(doc.get('schema_version')) is int, 'integer model schema required')
    need(type(doc.get('files')) is list and all(type(row) is dict and type(row.get('bytes')) is int
         for row in doc['files']), 'integer model file sizes required')
    need(doc == model_document(), 'only the exact official distilled4B snapshot/declared terms are supported')
    return doc['files']


def validate_backend_document(doc, root):
    shape(doc, ('schema_version', 'kind', 'python', 'packages', 'wheel_lock'), 'backend')
    need(type(doc['schema_version']) is int and doc['schema_version'] == 1 and
         doc['kind'] == 'klein4b_diffusers_backend', 'unsupported backend document')
    need(type(doc['python']) is str and re.fullmatch(r'3\.12\.\d+', doc['python']), 'Python3.12 patch pin required')
    need(doc['packages'] == PACKAGES, 'only the qualified package profile is supported')
    lock = check_file(doc['wheel_lock'], root)
    versions = {}
    for line in lock.read_text(encoding='utf-8').splitlines():
        match = re.fullmatch(r'([A-Za-z0-9_.-]+)==([A-Za-z0-9.+_-]+) --hash=sha256:([0-9a-f]{64})', line)
        need(match is not None, 'each wheel-lock row needs an exact version and SHA256')
        name = match[1].lower().replace('_', '-')
        need(name not in versions, 'duplicate wheel-lock package')
        versions[name] = match[2]
    need(all(versions.get(name.lower().replace('_', '-')) == version for name, version in PACKAGES.items()),
         'wheel lock does not bind every core package')


def validate_config(doc):
    shape(doc, ('schema_version', 'kind', 'purpose', 'mode', 'width', 'height', 'seed', 'prompt',
                'reference', 'num_inference_steps', 'guidance_scale'), 'request')
    need(type(doc['schema_version']) is int and doc['schema_version'] == 1 and
         doc['kind'] == 'klein4b_image_request', 'unsupported request')
    need(doc['purpose'] == 'visual_reference_candidate', 'runtime/PBR requests are not admitted')
    need(doc['mode'] in {'text', 'reference'}, 'unsupported mode')
    width, height = doc['width'], doc['height']
    need(type(width) is int and type(height) is int and 256 <= width <= 1024 and 256 <= height <= 1024,
         'pilot sides must be integers256..1024')
    need(width % 16 == height % 16 == 0 and width * height <= 1024**2, 'invalid packed-VAE output dimensions')
    need(type(doc['seed']) is int and 0 <= doc['seed'] < 2**63, 'invalid local seed')
    need(type(doc['prompt']) is str and 0 < len(doc['prompt'].strip()) <= 5000, 'bounded nonempty prompt required')
    need(type(doc['num_inference_steps']) is int and doc['num_inference_steps'] == 4 and
         type(doc['guidance_scale']) in (float, int) and doc['guidance_scale'] == 1.0,
         'distilled pilot requires4steps/guidance1')
    need((doc['reference'] is None) == (doc['mode'] == 'text'), 'reference/mode differs')


def png_header(path):
    with Path(path).open('rb') as stream:
        head = stream.read(33)
    need(len(head) == 33 and head[:8] == b'\x89PNG\r\n\x1a\n' and head[8:16] == b'\x00\x00\x00\rIHDR',
         'PNG IHDR required')
    need(zlib.crc32(head[12:29]) == struct.unpack('>I', head[29:33])[0], 'invalid IHDR CRC')
    width, height, depth, color, compression, filtering, interlace = struct.unpack('>IIBBBBB', head[16:29])
    need(width > 0 and height > 0 and depth == 8 and color in (2, 6) and
         compression == filtering == 0 and interlace in (0, 1), 'RGB/RGBA8 PNG required')
    return width, height


def check_aspect(source_width, source_height, output_width, output_height):
    need(source_width * output_height == source_height * output_width, 'reference aspect differs; no crop/stretch')


def output_location(out_root, run_id, protected):
    root = directory(out_root)
    need(type(run_id) is str and re.fullmatch(r'[a-z][a-z0-9_-]{0,63}', run_id), 'simple run ID required')
    out = root / run_id
    need(not out.exists(), 'old output must not be overwritten')
    for path in protected:
        path = directory(path)
        need(not out.is_relative_to(path) and not path.is_relative_to(out), 'output overlaps protected inputs/cache')
    return out


def prepare_request(args):
    inputs, model_root, cache = directory(args.input_root), directory(args.model_root), directory(args.cache_root)
    for protected in (inputs, model_root):
        need(not cache.is_relative_to(protected) and not protected.is_relative_to(cache), 'cache overlaps input/model')
    request, request_pin = load_document(args.config, args.config_sha256)
    model, model_pin = load_document(args.model_manifest, args.model_manifest_sha256)
    backend, backend_pin = load_document(args.backend_manifest, args.backend_manifest_sha256)
    validate_config(request)
    rows = validate_model_document(model)
    validate_backend_document(backend, Path(args.backend_manifest).absolute().parent)
    for row in rows:
        check_file(row, model_root)
    actual_files = {path.relative_to(model_root).as_posix() for path in model_root.rglob('*') if path.is_file()}
    need(actual_files == {row['path'] for row in rows}, 'extra/missing model snapshot member')
    reference = None
    if request['reference'] is not None:
        reference = check_file(request['reference'], inputs)
        check_aspect(*png_header(reference), request['width'], request['height'])
    out = output_location(args.out_root, args.run_id, (inputs, model_root, cache))
    return {'request': request, 'backend': backend, 'files': rows, 'reference': reference,
            'model_root': model_root, 'cache_root': cache, 'input_root': inputs, 'out': out,
            'backend_root': Path(args.backend_manifest).absolute().parent,
            'documents': [request_pin, model_pin, backend_pin]}


def _dump(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')


def _offline_cache(root):
    for key in ('TEMP', 'TMP', 'TMPDIR', 'HF_HOME', 'HF_HUB_CACHE', 'HF_XET_CACHE', 'HF_ASSETS_CACHE',
                'XDG_CACHE_HOME', 'TORCH_HOME', 'MPLCONFIGDIR', 'NUMBA_CACHE_DIR', 'CUDA_CACHE_PATH',
                'TRITON_CACHE_DIR', 'HF_MODULES_CACHE', 'TORCHINDUCTOR_CACHE_DIR', 'PIP_CACHE_DIR'):
        path = root / key
        path.mkdir(exist_ok=True)
        os.environ[key] = str(path)
    os.environ.update(HF_HUB_OFFLINE='1', TRANSFORMERS_OFFLINE='1', HF_HUB_DISABLE_TELEMETRY='1',
                      HF_HUB_DISABLE_XET='1', DO_NOT_TRACK='1')


def generate(prepared, authorization):
    """One caller-authorized GPU operation. Optional packages stay lazy."""
    shape(authorization, ('schema_version', 'purpose', 'model_revision', 'exclusive_gpu'), 'GPU authorization')
    need(type(authorization['schema_version']) is int and authorization['schema_version'] == 1 and
         authorization['purpose'] == 'offline_klein4b_candidate' and authorization['exclusive_gpu'] is True and
         authorization['model_revision'] == MODEL_REVISION, 'explicit owner GPU authorization required')
    need(platform.python_version() == prepared['backend']['python'], 'Python runtime differs from backend manifest')
    need({name: importlib.metadata.version(name) for name in PACKAGES} == PACKAGES, 'installed package profile differs')
    _offline_cache(prepared['cache_root'])
    import torch
    from PIL import Image
    from diffusers import Flux2KleinPipeline
    request, out = prepared['request'], prepared['out']
    image, preprocessing = None, None
    if prepared['reference'] is not None:
        with Image.open(prepared['reference']) as source:
            source.load()
            need(source.mode in {'RGB', 'RGBA'}, 'RGB/opaqueRGBA input required')
            if source.mode == 'RGBA':
                need(source.getchannel('A').getextrema() == (255, 255), 'transparent input needs authored background')
            check_aspect(*source.size, request['width'], request['height'])
            source_size, source_mode = source.size, source.mode
            image = source.convert('RGB').resize((request['width'], request['height']), Image.Resampling.LANCZOS)
        image.save(out / 'reference_input_rgb.png')
        preprocessing = {'source_size': list(source_size), 'source_mode': source_mode,
                         'input_size': [request['width'], request['height']], 'operation': 'proportional LANCZOS, no crop/stretch',
                         'file': file_pin(out / 'reference_input_rgb.png', out)}
    need(torch.cuda.is_available(), 'CUDA GPU required for this initial backend')
    free, total = torch.cuda.mem_get_info()
    need(free >= 18_000 * 1024**2, 'initial pilot profile requires18000MiB free')
    torch.cuda.reset_peak_memory_stats()
    load_started = time.monotonic()
    pipe = Flux2KleinPipeline.from_pretrained(str(prepared['model_root']), torch_dtype=torch.bfloat16,
                local_files_only=True, use_safetensors=True, low_cpu_mem_usage=True)
    need(pipe.config.is_distilled is True, 'loaded snapshot is not distilled')
    pipe.enable_model_cpu_offload()
    pipe.set_progress_bar_config(disable=True)
    loaded = time.monotonic() - load_started
    torch.cuda.synchronize()
    started = time.monotonic()
    images = pipe(image=image, prompt=request['prompt'], width=request['width'], height=request['height'],
                  num_inference_steps=4, guidance_scale=1.0, num_images_per_prompt=1,
                  generator=torch.Generator(device='cpu').manual_seed(request['seed'])).images
    torch.cuda.synchronize()
    need(len(images) == 1 and images[0].size == (request['width'], request['height']), 'unexpected generated output')
    images[0].save(out / 'visual_candidate.png')
    result = {'preprocessing': preprocessing, 'output': file_pin(out / 'visual_candidate.png', out),
              'gpu': {'name': torch.cuda.get_device_name(), 'free_bytes_before': free, 'total_bytes': total},
              'model_load_wall_seconds': loaded, 'inference_wall_seconds': time.monotonic() - started,
              'peak_allocated_bytes': torch.cuda.max_memory_allocated(), 'peak_reserved_bytes': torch.cuda.max_memory_reserved(),
              'peak_scope': 'PyTorch process allocations from before load through inference; not whole-GPU peak'}
    pipe.maybe_free_model_hooks()
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--print-model-manifest', action='store_true')
    for name in ('config', 'model-manifest', 'backend-manifest'):
        parser.add_argument('--' + name, type=Path)
        parser.add_argument('--' + name + '-sha256')
    for name in ('input-root', 'model-root', 'cache-root', 'out-root', 'gpu-authorization'):
        parser.add_argument('--' + name, type=Path)
    parser.add_argument('--gpu-authorization-sha256')
    parser.add_argument('--run-id')
    parser.add_argument('--phase', choices=('preflight', 'generate'))
    args = parser.parse_args()
    if args.print_model_manifest:
        print(json.dumps(model_document(), indent=2))
        return
    need(all(getattr(args, key) is not None for key in ('config', 'config_sha256', 'model_manifest',
        'model_manifest_sha256', 'backend_manifest', 'backend_manifest_sha256', 'input_root', 'model_root',
        'cache_root', 'out_root', 'run_id', 'phase')), 'explicit documents, roots, run ID and phase required')
    authorization, authorization_pin = None, None
    if args.phase == 'generate':
        need(args.gpu_authorization is not None and args.gpu_authorization_sha256 is not None,
             'pinned owner GPU authorization required')
        authorization, authorization_pin = load_document(args.gpu_authorization, args.gpu_authorization_sha256)
    prepared = prepare_request(args)
    out = prepared['out']
    out.mkdir()
    report = {'schema_version': 1, 'status': 'RUNNING', 'phase': args.phase, 'documents': prepared['documents'],
              'producer': file_pin(Path(__file__).absolute(), Path(__file__).absolute().parent),
              'model_id': MODEL_ID, 'model_revision': MODEL_REVISION, 'request': prepared['request'],
              'gpu_authorization': authorization_pin, 'runtime_asset_admission': 'NOT_GRANTED',
              'limits': ['Ordinary visual candidate only; no PBR, model geometry or calibrated-view claim.',
                         'Preflight checks PNG header only; full decoding is part of explicit generation.',
                         'ModelApache2 is separate from backend/CUDA/input terms; no legal clearance assertion.',
                         'Caller owns process deadlines and closure; this receipt does not prove process closure.']}
    _dump(out / 'receipt.json', report)
    try:
        if args.phase == 'generate':
            report.update(generate(prepared, authorization))
            report['status'] = 'GENERATED_VISUAL_CANDIDATE_NOT_ADMITTED'
        else:
            report['status'] = 'PREFLIGHT_ONLY_NO_MODEL_LOAD'
        for row in prepared['files']:
            check_file(row, prepared['model_root'])
        validate_backend_document(prepared['backend'], prepared['backend_root'])
        if prepared['request']['reference'] is not None:
            check_file(prepared['request']['reference'], prepared['input_root'])
        for document in prepared['documents'] + ([authorization_pin] if authorization_pin else []):
            load_document(document['absolute_path'], document['sha256'])
        report['inputs_unchanged'] = True
    except BaseException as error:
        report.update(status='FAIL_RETAINED', failure=repr(error))
        raise
    finally:
        _dump(out / 'receipt.json', report)
    print(report['status'])


if __name__ == '__main__':
    main()
