#!/usr/bin/env python3
"""Compare a real-game capture frame with a sim render at matched camera position.
Usage: visual_diff.py real.png sim.png out.png  — produces side-by-side + diff stats
"""
import sys
import numpy as np
from PIL import Image

real = np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(float)
sim = np.asarray(Image.open(sys.argv[2]).convert('RGB')).astype(float)

# scale sim render to match real frame height if needed (real is 2560x1920 fullscreen crop)
# assumes both inputs are pre-cropped to same content region and shape
if real.shape != sim.shape:
    h = min(real.shape[0], sim.shape[0])
    w = min(real.shape[1], sim.shape[1])
    real = real[:h, :w]; sim = sim[:h, :w]

diff = np.abs(real - sim).mean(axis=2)
print('mean abs diff %.1f  median %.1f  p90 %.1f  max %.0f' % (
    diff.mean(), np.median(diff), np.percentile(diff, 90), diff.max()))
# region of worst divergence
gy, gx = np.unravel_index(np.argsort(diff.ravel())[-5000:], diff.shape)
print('worst cluster centroid y %d x %d (of %dx%d)' % (int(gy.mean()), int(gx.mean()), diff.shape[0], diff.shape[1]))
side = np.concatenate([real, sim, np.repeat(diff[:, :, None], 3, axis=2) * 4], axis=1).astype(np.uint8)
Image.fromarray(side).save(sys.argv[3])
