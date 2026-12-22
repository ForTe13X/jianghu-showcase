"""Stdlib gates only: no fake GPU/model-success path and no model download."""
from pathlib import Path
import copy
import hashlib
import json
import os
import struct
import subprocess
import sys
import tempfile
import unittest
import zlib

from tools.asset_prep import klein_frontend as front


def request():
    return {'schema_version': 1, 'kind': 'klein4b_image_request', 'purpose': 'visual_reference_candidate',
            'mode': 'text', 'width': 1024, 'height': 640, 'seed': 17, 'prompt': 'A quiet keeper hut.',
            'reference': None, 'num_inference_steps': 4, 'guidance_scale': 1.0}


def png(width, height):
    def chunk(name, data):
        return struct.pack('>I', len(data)) + name + data + struct.pack('>I', zlib.crc32(name + data))
    header = struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)
    pixels = (b'\0' + b'\x60\x70\x80' * width) * height
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header) + chunk(b'IDAT', zlib.compress(pixels)) + chunk(b'IEND', b'')


class KleinDocumentTests(unittest.TestCase):
    def test_supported8by5_request_and_local_seed(self):
        front.validate_config(request())
        front.check_aspect(1280, 800, 1024, 640)

    def test_square_crop_is_rejected(self):
        with self.assertRaises(front.FrontendError):
            front.check_aspect(1280, 800, 1024, 1024)

    def test_rotated_or_stretched_reference_is_rejected(self):
        with self.assertRaises(front.FrontendError):
            front.check_aspect(800, 1280, 1024, 640)

    def test_request_cannot_silently_select_base_sampling(self):
        for field, value in [('num_inference_steps', 50), ('guidance_scale', 4.0)]:
            doc = request()
            doc[field] = value
            with self.subTest(field=field), self.assertRaises(front.FrontendError):
                front.validate_config(doc)

    def test_runtime_or_pbr_purpose_is_rejected(self):
        for purpose in ('runtime_asset', 'pbr_material'):
            doc = request()
            doc['purpose'] = purpose
            with self.subTest(purpose=purpose), self.assertRaises(front.FrontendError):
                front.validate_config(doc)

    def test_invalid_dimensions_and_bool_are_rejected(self):
        for width, height in [(1000, 640), (2048, 1280), (True, 640), (0, 640)]:
            doc = request()
            doc.update(width=width, height=height)
            with self.subTest(size=(width, height)), self.assertRaises(front.FrontendError):
                front.validate_config(doc)

    def test_reference_and_mode_must_agree(self):
        doc = request()
        doc['mode'] = 'reference'
        with self.assertRaises(front.FrontendError):
            front.validate_config(doc)

    def test_unknown_request_fields_rejected(self):
        doc = request()
        doc['strength'] = 0.5
        with self.assertRaises(front.FrontendError):
            front.validate_config(doc)

    def test_duplicate_keys_and_nonfinite_json_rejected(self):
        for data in (b'{"seed":1,"seed":2}', b'{"guidance_scale":NaN}'):
            with self.subTest(data=data), self.assertRaises(front.FrontendError):
                front.decode(data)

    def test_exact_official_declaration_has20files_no_duplicate_root_checkpoint(self):
        doc = front.model_document()
        self.assertEqual(len(front.validate_model_document(doc)), 20)
        self.assertEqual(sum(row['bytes'] for row in doc['files']), 15980151320)
        self.assertNotIn('flux-2-klein-4b.safetensors', {row['path'] for row in doc['files']})
        # Declaration only: this test does not instantiate or verify fake weights.

    def test_base9b_floatingrevision_or_licence_drift_is_rejected(self):
        for key, value in [('repository', 'black-forest-labs/FLUX.2-klein-base-4B'),
                           ('repository', 'black-forest-labs/FLUX.2-klein-9B'),
                           ('revision', 'main'), ('license', 'MIT'), ('schema_version', True)]:
            doc = front.model_document()
            doc[key] = value
            with self.subTest(key=key, value=value), self.assertRaises(front.FrontendError):
                front.validate_model_document(doc)

    def test_missing_extra_or_changed_official_component_is_rejected(self):
        doc = front.model_document()
        for files in (doc['files'][:-1], doc['files'] + [copy.deepcopy(doc['files'][0])]):
            altered = copy.deepcopy(doc)
            altered['files'] = files
            with self.assertRaises(front.FrontendError):
                front.validate_model_document(altered)
        doc['files'][0]['sha256'] = '0' * 64
        with self.assertRaises(front.FrontendError):
            front.validate_model_document(doc)

    def test_module_help_does_not_need_ml_imports(self):
        command = [sys.executable, '-I', '-B', '-c',
                   'import runpy,sys;sys.path.insert(0,sys.argv[1]);'
                   'runpy.run_module("tools.asset_prep.klein_frontend",run_name="probe");'
                   'assert not any(n in sys.modules for n in ("torch","diffusers","transformers","PIL"))',
                   str(Path(__file__).resolve().parents[2])]
        result = subprocess.run(command, capture_output=True, timeout=30)
        self.assertEqual(result.returncode, 0, result.stderr.decode('utf-8', 'replace'))


class KleinFileTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix='klein_gate_', dir=os.environ.get('ASSET_PREP_TEST_TMP'))
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name).resolve()
        self.inputs, self.models, self.cache, self.outputs = [self.root / name for name in ('inputs', 'models', 'cache', 'outputs')]
        for path in (self.inputs, self.models, self.cache, self.outputs):
            path.mkdir()

    def test_changed_same_size_file_is_detected(self):
        path = self.inputs / 'source.txt'
        path.write_bytes(b'abc')
        row = front.file_pin(path, self.inputs)
        front.check_file(row, self.inputs)
        path.write_bytes(b'abd')
        with self.assertRaises(front.FrontendError):
            front.check_file(row, self.inputs)

    def test_parent_windows_absolute_or_backslash_paths_rejected(self):
        for value in ('../old.png', '/tmp/old.png', 'C:/old.png', 'folder\\old.png', 'a//b', './a'):
            with self.subTest(value=value), self.assertRaises(front.FrontendError):
                front.relative_path(value)

    def test_header_aspect_and_corruption(self):
        path = self.inputs / 'owned.png'
        path.write_bytes(png(128, 80))
        self.assertEqual(front.png_header(path), (128, 80))
        front.check_aspect(*front.png_header(path), 1024, 640)
        data = bytearray(path.read_bytes())
        data[29] ^= 1
        path.write_bytes(data)
        with self.assertRaises(front.FrontendError):
            front.png_header(path)

    def test_old_output_and_output_alias_are_rejected(self):
        (self.outputs / 'old').mkdir()
        for run_id in ('old', '../new', 'a/b', ''):
            with self.subTest(run_id=run_id), self.assertRaises(front.FrontendError):
                front.output_location(self.outputs, run_id, (self.inputs, self.models, self.cache))

    def test_output_cannot_write_inside_any_protected_root(self):
        for root in (self.inputs, self.models, self.cache):
            with self.subTest(root=root), self.assertRaises(front.FrontendError):
                front.output_location(root, 'candidate', (self.inputs, self.models, self.cache))

    def test_safe_output_check_does_not_create_a_directory(self):
        out = front.output_location(self.outputs, 'candidate', (self.inputs, self.models, self.cache))
        self.assertEqual(out, self.outputs / 'candidate')
        self.assertFalse(out.exists())

    def test_backend_lock_compatibility_and_postedit_detection(self):
        path = self.inputs / 'wheels.lock'
        path.write_text('\n'.join(name + '==' + version + ' --hash=sha256:' + '0' * 64
                                 for name, version in front.PACKAGES.items()) + '\n', encoding='utf-8')
        doc = {'schema_version': 1, 'kind': 'klein4b_diffusers_backend', 'python': '3.12.14',
               'packages': dict(front.PACKAGES), 'wheel_lock': front.file_pin(path, self.inputs)}
        front.validate_backend_document(doc, self.inputs)
        path.write_text(path.read_text(encoding='utf-8').replace('0.37.0', '0.38.0'), encoding='utf-8')
        with self.assertRaises(front.FrontendError):
            front.validate_backend_document(doc, self.inputs)
        # A source-lock gate only; zero fixture hashes never authorize wheel installation.

    def test_cache_cannot_be_ancestor_or_descendant_of_inputs(self):
        from types import SimpleNamespace
        for cache, inputs in [(self.root, self.inputs), (self.inputs / 'nested', self.inputs)]:
            cache.mkdir(exist_ok=True)
            args = SimpleNamespace(input_root=inputs, model_root=self.models, cache_root=cache)
            with self.subTest(cache=cache), self.assertRaisesRegex(front.FrontendError, 'cache overlaps'):
                front.prepare_request(args)


if __name__ == '__main__':
    unittest.main()
