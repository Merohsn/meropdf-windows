#!/usr/bin/env python3
"""Build the Windows .ico from his master artwork: whole drawing from 48 px up, the M alone below it.

  python3 packaging/ico_frames.py assets/app-icon/meropdf-editor-2048.png assets/app-icon/pdfcraft.ico

The rule, as he set it on 28 December 2026:

  48 px and up   his drawing whole and uncropped, fitted to the square by its height, centred on the white
                 plate: the same picture the Android launcher shows.
  below 48 px    the wordmark dropped, the mark (the M, the page, the pen and the star) on the same white
                 plate. The mark keeps the scale it has in the large frames - it is not enlarged to fill
                 the small one - so the icon does not jump when Windows switches size; only the wordmark
                 goes away. Below about 24 px the wordmark is a smear, which is why it goes.

Nothing is redrawn: every pixel is his, scaled. The plate is his solid white, edge to edge, with no border.

Frames already in the output file at 48 px and above are kept byte for byte, so re-running this never
changes the sizes he has already approved.
"""
import struct
import sys

from PIL import Image

SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)
SMALL_BELOW = 48
WORK = 1024          # the composition is built here and reduced to each size in one area average
PLATE = (255, 255, 255)


def drawing(master):
    """His artwork alone: the master trimmed to the drawing's bounding box."""
    import numpy as np
    a = np.asarray(master).astype(int)
    ink = (a.sum(axis=2) < 720)
    ys, xs = np.nonzero(ink)
    return master.crop((xs.min(), ys.min(), xs.max() + 1, ys.max() + 1))


def mark_block(piece):
    """The part of the drawing above the first empty row band below its top third: the M and its
    companions, without the wordmark."""
    import numpy as np
    a = np.asarray(piece).astype(int)
    ink = (a.sum(axis=2) < 720)
    rows = ink.sum(axis=1)
    start = int(piece.height * 0.35)
    run = None
    for y in range(start, piece.height):
        if rows[y] == 0:
            if run is None:
                run = y
        else:
            if run is not None:
                return piece.crop((0, 0, piece.width, run))
            run = None
    return piece


def compose(piece, height_fraction):
    h = int(round(WORK * height_fraction))
    w = int(round(piece.width * h / piece.height))
    art = piece.resize((w, h), Image.LANCZOS)
    canvas = Image.new("RGB", (WORK, WORK), PLATE)
    canvas.paste(art, ((WORK - w) // 2, (WORK - h) // 2))
    return canvas


def existing_large(path):
    out = {}
    try:
        for s in SIZES:
            im = Image.open(path)
            im.size = (s, s)
            im.load()
            if s >= SMALL_BELOW:
                out[s] = im.convert("RGBA").copy()
    except Exception:
        return {}
    return out


def main():
    master_path, out_path = sys.argv[1], sys.argv[2]
    master = Image.open(master_path).convert("RGB")
    piece = drawing(master)
    mark = mark_block(piece)
    print("master %s, drawing %dx%d, mark %dx%d (%.1f%% of the drawing's height)"
          % (master_path, piece.width, piece.height, mark.width, mark.height,
             100.0 * mark.height / piece.height))

    keep = existing_large(out_path)
    frames = []
    for s in SIZES:
        if s >= SMALL_BELOW and s in keep:
            frames.append((s, keep[s]))
            continue
        if s >= SMALL_BELOW:
            canvas = compose(piece, 1.0)
        else:
            canvas = compose(mark, mark.height / piece.height)
        frames.append((s, canvas.resize((s, s), Image.BOX).convert("RGBA")))
        print("  rendered %d px (%s)" % (s, "whole drawing" if s >= SMALL_BELOW else "the mark alone"))

    blobs = []
    for s, im in frames:
        import io
        b = io.BytesIO()
        im.save(b, format="PNG", optimize=True)
        blobs.append(b.getvalue())

    head = struct.pack("<HHH", 0, 1, len(frames))
    entries, data, offset = b"", b"", 6 + 16 * len(frames)
    for (s, _im), blob in zip(frames, blobs):
        entries += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
        data += blob
    open(out_path, "wb").write(head + entries + data)
    print("wrote", out_path, "with", len(frames), "frames")


if __name__ == "__main__":
    main()
