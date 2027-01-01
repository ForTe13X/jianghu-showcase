"""Make the mono contact samples for Bevy from the original Sound takes.

Original OpenAI Sound foley made for Jianghu on 2026-12-31 and 2027-01-01.
No third-party recording, music or speech. The source WAVs remain outside
the game. Identify them by content, independent of the artist's filenames.
Intervals below are in milliseconds, with the end excluded.

    python -B -m tools.art.cut_song_foley SOURCE NEW_OUTPUT

Write to a new directory for comparison. Never update a runtime asset in
place. Requires Python 3 and NumPy, no external encoder or game process.
"""
import argparse
import hashlib
import wave
from pathlib import Path

import numpy as np


HZ = 48_000
TAKES = (
    ("Steel1", "6b6c1bf21357a25e0cbb842bcbdbb572e910b0131a4eb8d8f009ccdd6f04e19e", (
        ("steel_touch", 254, 690),
        ("steel_bind", 1882, 2470),
        ("edge_drag", 3688, 4235),
        ("guard", 5448, 5900),
    )),
    ("Edge1", "829994c624283ec94c94314797c68fbc071f142e8eb2b2092be3765b81adb264", (
        ("cut", 457, 814),
        ("zip", 1845, 2180),
        ("flick", 4300, 4548),
        ("pair", 5750, 6200),
    )),
    ("Sweep1", "41c0101be2493258bd7c57c3eba402244bdb6a2eb2553997e3af83c35a63106e", (
        ("pass", 305, 938),
        ("weight", 2078, 2700),
    )),
    ("Contact1", "70644912cf014984e013e81967aad9f6039c2cab587d66d3002494a13096cc3c", (
        ("pad", 217, 520),
        ("timber", 1581, 1852),
        ("knock", 2943, 3295),
        ("kick", 4506, 4780),
        ("slats", 5891, 6580),
    )),
    ("Sleeves1", "7574f9d1ad1d1e443136e013c06dd42a70021a8bc7f0d74e43bb29cc93acd048", (
        ("snap", 374, 579),
        ("sleeve", 2455, 2740),
        ("silk", 3582, 3770),
    )),
    ("Step1", "6868c09d86f339aac71f5934721c6aa43fb052412a402816110e63857ce0b076", (
        ("stone", 210, 527),
        ("grit", 1725, 1911),
        ("board", 2927, 3224),
        ("earth", 4717, 5002),
        ("soft", 5929, 6277),
        ("grass", 7510, 7711),
    )),
    ("Hoof1", "bf8546dac32c91e49c3ec4c06f3fcb35b72e4526d8c9955990af71aabc018946", (
        ("hoof", 0, 340),
        ("shoe", 1502, 1611),
        ("clop", 3007, 3270),
        ("rings", 4948, 5208),
    )),
    ("Bridle1", "f2d857c86badd7a573e81f9ae3e4ca0ac71468fb22cafd40a9b5228ccab77768", (
        ("hoof_press", 159, 345),
        ("hoof_drag", 1829, 2042),
        ("hoof_tap", 3846, 4025),
        ("hoof_plant", 4683, 4855),
        ("hoof_knock", 5458, 5667),
        ("hoof_scrape", 6156, 6375),
    )),
    ("Tack1", "61090a6ee76598e85e75640337de0c66cb2adb69f49f075b112a939b46689f28", (
        ("saddle", 4570, 4846),
        ("leather", 570, 860),
    )),
    ("Horse1", "8bd6c05e800776eea0745b2c9d3f9f1378ca2920653fd7dfcd8866f8789d99ca", (
        ("neigh", 63, 1788),
    )),
    ("Water1", "c295e076144c605e76d5a76f041c2bd9a132a1a57861083b2613ea0be6fa6e15", (
        ("splash", 108, 798),
        ("lift", 1628, 2020),
        ("wade", 3349, 4178),
    )),
    ("Porcelain1", "cc03f489daa10054b9088cc6204b70eebabf92fce7ea11da917f0ed24afbff43", (
        ("cup", 536, 840),
        ("pot", 4006, 4290),
        ("saucer", 6354, 6669),
    )),
    ("Counter1", "333ef682998d015f1cb23eaf48f4547d904c549e0eac171d90bc26a085dca220", (
        ("coins", 98, 495),
        ("shuttle", 715, 907),
        ("cash", 3471, 4011),
    )),
    ("Wok1", "00577979a741d5e3e6d227af7c7808931c95cf685f4622376f0169c7ebf260ad", (
        ("sizzle", 1280, 1960),
    )),
    ("Break1", "d5e822f0c789da89927bbf005e95f0b19557a8fdb800e50a13a26142473bbdbf", (
        ("jar", 289, 1215),
        ("shards", 876, 1940),
    )),
    ("Marsh1", "78bde2251f9e9bc966d5c7f2b9930447f30d3495268efdc99fdd5f0689726962", (
        ("herald", 1802, 2300),
        ("bugle", 2340, 2868),
    )),
    ("Flare1", "30a18033ae9c9e88d3f550326c2107bdbfd014e7fc4bfda5d0c0b4c2c153f4d4", (
        ("flare", 374, 820),
        ("billow", 1356, 2011),
        ("ember", 5059, 5198),
    )),
)


def prepare(samples, source):
    # Remove subsonic microphone movement. A centred window keeps the
    # attack in sync with the cue at both output rates.
    window = np.hanning(1201)
    x = samples - np.convolve(samples, window/window.sum(), mode="same")
    if source in ("Hoof1", "Bridle1", "Steel1", "Counter1", "Porcelain1", "Break1", "Wok1"):
        # Round down the high metallic edge before live decimation.
        x = np.convolve(x, [.06, .24, .4, .24, .06], mode="same")
    peak = abs(x).max()
    if not .001 < peak < 1.5:
        raise ValueError(f"Bad level in {source}")
    drive = 1.85 if source in ("Sweep1", "Step1", "Hoof1", "Bridle1") else 1.35
    x = np.tanh(x*(drive/peak)) * (.82/np.tanh(drive))
    x[:72] *= np.sin(np.linspace(0, np.pi/2, 72))**2
    end = min(len(x)//5, 1920)
    x[-end:] *= np.cos(np.linspace(0, np.pi/2, end))**2
    return np.rint(32767.*x).astype("<i2")


def cut(root, dest):
    index = {hashlib.sha256(p.read_bytes()).hexdigest(): p
             for p in root.rglob("*.wav") if p.is_file() and not p.is_symlink()}
    missing = [take for take, digest, _ in TAKES if digest not in index]
    if missing:
        raise ValueError(f"Missing or changed originals: {missing}")
    dest.mkdir(parents=True, exist_ok=False)
    for take, digest, slices in TAKES:
        with wave.open(str(index[digest]), "rb") as src:
            if (src.getframerate(), src.getnchannels(), src.getsampwidth()) != (HZ, 2, 2):
                raise ValueError(f"Expected 48 kHz stereo PCM16: {take}")
            mono = np.frombuffer(src.readframes(src.getnframes()), "<i2").reshape(-1, 2).mean(1)/32768.
        for name, start, stop in slices:
            if not 0 <= start < stop <= len(mono)//48 or stop-start < 50:
                raise ValueError(f"Invalid cut: {name}")
            data = prepare(mono[start*48:stop*48], take)
            with (dest / (name+".wav")).open("xb") as sink, wave.open(sink, "wb") as wav:
                wav.setparams((1, 2, HZ, len(data), "NONE", "not compressed"))
                wav.writeframes(data.tobytes())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    cut(args.source, args.destination)
