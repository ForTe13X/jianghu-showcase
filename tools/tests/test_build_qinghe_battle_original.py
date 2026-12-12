"""Real archive and pixel mutations for the closed A60 converter; no Godot/Git writes."""
from pathlib import Path
import copy, io, json, shutil, tempfile, unittest
from tools import build_qinghe_battle_original as build
from PIL import Image

REPO = Path(__file__).resolve().parents[2]


class OriginalBattleBuildTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.payloads = build.reconstruct(REPO)

    def test_all_thirteen_runtime_files_rebuild_without_reading_runtime_inputs(self):
        for name, raw in self.payloads.items():
            self.assertEqual(raw, (REPO / build.RUNTIME_REL / name).read_bytes(), name)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            shutil.copytree(REPO / build.ARCHIVE_REL, root / build.ARCHIVE_REL)
            self.assertFalse((root / build.RUNTIME_REL).exists())
            self.assertEqual(build.reconstruct(root), self.payloads)

    def test_real_missing_extra_reencoded_and_obstacle_archive_bytes_reject(self):
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            archive = repo / build.ARCHIVE_REL
            shutil.copytree(REPO / build.ARCHIVE_REL, archive)
            self.assertEqual(build.verify_archive(repo), archive)
            selected = archive / build.SPEC['cell_inputs'][0]['archive_png']
            original = selected.read_bytes()
            selected.unlink()
            with self.assertRaisesRegex(ValueError, 'E_ARCHIVE_CLOSURE'):
                build.verify_archive(repo)
            selected.write_bytes(original)
            selected.write_bytes(original + b'\n')
            with self.assertRaisesRegex(ValueError, 'E_ARCHIVE_BYTES'):
                build.verify_archive(repo)
            selected.write_bytes(original)
            extra = archive / 'extra.txt'
            extra.write_text('not selected', encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'E_ARCHIVE_CLOSURE'):
                build.verify_archive(repo)
            extra.unlink()
            (archive / 'empty_extra').mkdir()
            with self.assertRaisesRegex(ValueError, 'E_ARCHIVE_DIRECTORY_CLOSURE'):
                build.verify_archive(repo)
            (archive / 'empty_extra').rmdir()
            obstacle = archive / build.SPEC['seed_paths']['environment.obstacles']
            original_obstacle = obstacle.read_bytes()
            obstacle.write_bytes(original_obstacle[:-1] + bytes([original_obstacle[-1] ^ 1]))
            with self.assertRaisesRegex(ValueError, 'E_ARCHIVE_BYTES'):
                build.verify_archive(repo)

    def test_selection_path_casefold_role_and_control_pin_reject(self):
        original = json.loads((REPO / build.ARCHIVE_REL / 'SELECTION_MANIFEST.json').read_bytes())
        build.validate_selection_structure(original)
        for path in ['../outside.png', '/absolute.png', 'C:/bad.png', 'a//b.png', 'a/./b.png', 'a\\b.png']:
            mutant = copy.deepcopy(original)
            mutant['members'][0]['archive_path'] = path
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, 'E_ARCHIVE_PATH'):
                build.validate_selection_structure(mutant)
        mutant = copy.deepcopy(original)
        mutant['members'][1]['archive_path'] = mutant['members'][0]['archive_path'].upper()
        with self.assertRaisesRegex(ValueError, 'E_ARCHIVE_CASEFOLD'):
            build.validate_selection_structure(mutant)
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            archive = repo / build.ARCHIVE_REL
            shutil.copytree(REPO / build.ARCHIVE_REL, archive)
            original['members'][0]['role'] = 'wrong_role'
            (archive / 'SELECTION_MANIFEST.json').write_bytes(build.json_bytes(original))
            with self.assertRaisesRegex(ValueError, 'E_SELECTION_PIN'):
                build.verify_archive(repo)

    def test_actual_file_link_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / 'target.txt'
            target.write_bytes(b'bytes')
            try:
                (root / 'alias.txt').symlink_to(target)
            except OSError as error:
                self.skipTest('OS does not permit link creation: ' + str(error))
            with self.assertRaisesRegex(ValueError, 'E_ARCHIVE_LINK'):
                build.physical_files(root)

    def test_source_alias_identity_and_bottom45_semantic_checks(self):
        item = build.SPEC['cell_inputs'][0]
        cell = item['cell']
        with Image.open(REPO / build.ARCHIVE_REL / item['archive_png']) as decoded:
            image = decoded.convert('RGBA')
        build.verify_source_image(image, cell)
        build.verify_cell_tuple(cell, cell)
        for field, value in [('source_path', 'frames/chen_yu/same_pixels.png'),
                ('source_packet', 'A59_ORIGINAL_V1'), ('translation', [0, -1]), ('frame_index', 9)]:
            mutant = copy.deepcopy(cell)
            mutant[field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, 'E_SOURCE_TUPLE'):
                build.verify_cell_tuple(mutant, cell)
        shifted = Image.new('RGBA', image.size)
        shifted.paste(image.crop((0, 1, 48, 48)), (0, 0))
        with self.assertRaisesRegex(ValueError, 'E_SOURCE_BOTTOM45'):
            build.verify_source_image(shifted, cell)
        changed = image.copy()
        changed.putpixel((0, 0), (13, 0, 0, 0))
        with self.assertRaisesRegex(ValueError, 'E_SOURCE_RGBA_IDENTITY'):
            build.verify_source_image(changed, cell)

    def test_unused_hidden_rgb_and_obstacle_pixel_semantics(self):
        images = {}
        for row in build.SPEC['manifest_template']['files']:
            if row['media_type'] == 'image/png':
                name = row['path'].removeprefix(build.ASSET_ROOT)
                images[row['id']] = Image.open(io.BytesIO(self.payloads[name])).convert('RGBA')
        build.verify_atlas_pixels(images)
        images['actor.a_he'].putpixel((48, 0), (7, 0, 0, 0))
        with self.assertRaisesRegex(ValueError, 'E_UNUSED_RGBA'):
            build.verify_atlas_pixels(images)
        images['actor.a_he'].putpixel((48, 0), (0, 0, 0, 0))
        images['environment.obstacles'].putpixel((0, 0), (13, 0, 0, 0))
        with self.assertRaisesRegex(ValueError, 'E_SOURCE_RGBA_IDENTITY'):
            build.verify_atlas_pixels(images)


if __name__ == '__main__':
    unittest.main()
