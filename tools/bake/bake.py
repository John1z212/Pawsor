"""Export Gau sprite packs: python tools/bake/bake.py (requires: playwright, pillow, numpy, Edge)"""
import base64, io, json, pathlib, wave, zipfile
import numpy as np
from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT, F = ROOT / "packs/gau", 320
RATE = 44100


def tone(f0, amp, formants, noise=0.0):
    """Synthesized vocalization: stack harmonics of f0 shaped by time-varying formant peaks (Hz)."""
    n, ph = len(f0), np.cumsum(f0) / RATE * 2 * np.pi
    x = np.zeros(n)
    for h in range(1, 26):
        fh = f0 * h
        gain = sum(g * np.exp(-(((fh - f) / bw) ** 2)) for f, bw, g in formants) + 0.04
        x += np.sin(ph * h) * gain * (fh < 9000) / h ** 0.35
    x = (x / np.abs(x).max() + noise * np.random.default_rng(7).normal(0, 0.3, n)) * amp
    return x / np.abs(x).max() * 0.8


def save(out, name, x):
    with wave.open(str(out / name), "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE)
        w.writeframes((x * 32767).astype("<i2").tobytes())


def sounds(out):
    t = np.linspace(0, 1, int(RATE * 0.55))
    k = lambda pts: np.interp(t, *zip(*pts))
    env = k([(0, 0), (.08, .7), (.35, 1), (.7, .7), (1, 0)])
    save(out, "meow.wav", tone(k([(0, 520), (.25, 760), (.55, 700), (1, 430)]) * (1 + .012 * np.sin(t * 22)), env,
         [(k([(0, 450), (.4, 1050), (1, 480)]), 260, 1), (k([(0, 2500), (.4, 1700), (1, 900)]), 380, .7), (3600, 600, .2)], .03))
    n = np.random.default_rng(3).normal(0, 1, int(RATE * .8)); n = n - np.convolve(n, np.ones(9) / 9, "same")
    s = np.linspace(0, 1, len(n)); hiss = n * np.interp(s, [0, .06, .6, 1], [0, 1, .6, 0]); save(out, "hiss.wav", hiss / np.abs(hiss).max() * .45)
    s = np.arange(int(RATE * 1.1)) / RATE; r = np.convolve(np.random.default_rng(5).normal(0, 1, len(s)), np.ones(60) / 60, "same")
    purr = r * (np.sin(2 * np.pi * 25 * s) > 0) * (.6 + .4 * np.sin(2 * np.pi * .9 * s)) * np.interp(s, [0, .1, 1, 1.1], [0, 1, 1, 0])
    purr = np.convolve(purr, np.ones(40) / 40, "same"); save(out, "purr.wav", purr / np.abs(purr).max() * .6)


def bake_skin(b, skin_id, label, lossless):
    out = ROOT / "packs" / skin_id
    out.mkdir(parents=True, exist_ok=True)
    clips = {}
    pg = b.new_page()
    pg.on("pageerror", lambda e: (_ for _ in ()).throw(RuntimeError(e)))
    pg.goto((pathlib.Path(__file__).parent / "rig.html").as_uri() + f"?bake&skin={skin_id}")
    meta = pg.evaluate("Object.fromEntries(Object.entries(CLIPS).map(([k,c])=>[k,{frames:c.n,ms:c.ms,loop:!!c.loop}]))")
    print(f"=== {label} ({skin_id}) ===", flush=True)
    for name, c in meta.items():
        im = Image.open(io.BytesIO(base64.b64decode(pg.evaluate("n=>sheet(n)", name).split(",")[1]))).convert("RGBA")
        a = np.asarray(im)[..., 3]
        for d in range(8):
            for i in range(c["frames"]):
                cell = a[d * F:(d + 1) * F, i * F:(i + 1) * F]
                assert (cell > 200).sum() > 4000, f"{skin_id}/{name} dir {d} frame {i}: nearly empty"
                edge = max(cell[0].max(), cell[-1].max(), cell[:, 0].max(), cell[:, -1].max())
                assert edge < 40, f"{skin_id}/{name} dir {d} frame {i}: clipped at border"
        if lossless:
            im.save(out / f"{name}.webp", lossless=True, method=4)
        else:
            im.save(out / f"{name}.webp", quality=82, method=4)
        if name == "sit":
            im.crop((0, 0, F, F)).crop((48, 60, 280, 292)).resize((256, 256), Image.LANCZOS).save(out / "icon.png")
        clips[name] = {"sheet": f"{name}.webp", **c}
        print(f"{name:8} {c['frames']:3} frames  {(out / f'{name}.webp').stat().st_size // 1024} KB", flush=True)
    pg.close()
    sounds(out)
    (out / "pack.json").write_text(json.dumps({"format": 1, "id": skin_id, "name": label, "author": "", "frame": F, "anchor": [160, 262],
        "reach": [60.5, 17.9], "directions": 8, "clips": clips, "sounds": {"meow": "meow.wav", "rage": "hiss.wav", "purr": "purr.wav"}}, ensure_ascii=False, indent=1), encoding="utf-8")
    with zipfile.ZipFile(ROOT / "packs" / f"{skin_id}.zip", "w") as z:
        for f in sorted(out.iterdir()):
            z.write(f, f.name)


def main():
    with sync_playwright() as p:
        b = p.chromium.launch(channel="msedge", args=["--use-angle=d3d11", "--ignore-gpu-blocklist"])
        bake_skin(b, "gau", "Gau", True)
        bake_skin(b, "cam", "Orange Cat", False)
        b.close()
    ico = Image.open(OUT / "icon.png")
    ico.save(ROOT / "src-tauri/icons/icon.png"); ico.save(ROOT / "src-tauri/icons/icon.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 256)])


if __name__ == "__main__":
    main()
