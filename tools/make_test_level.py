"""Build custom test-level strings for real-binary physics validation.

Level string format: header kv pairs, ';', then objects as comma-separated
key/value pairs terminated by ';'. Objects positioned by CENTER on the 30-unit
editor grid (x=15 is first grid column center).
"""
import base64, gzip

HEADER = (
    # colors: use simple defaults copied from the empty test level template
    "kS38,1_40_2_125_3_255_11_255_12_255_13_255_4_-1_6_1000_7_1_15_1_18_0_8_1"
    "|1_0_2_102_3_255_11_255_12_255_13_255_4_-1_6_1001_7_1_15_1_18_0_8_1"
    "|1_0_2_102_3_255_11_255_12_255_13_255_4_-1_6_1009_7_1_15_1_18_0_8_1"
    "|1_255_2_255_3_255_11_255_12_255_13_255_4_-1_6_1002_5_1_7_1_15_1_18_0_8_1"
    "|1_40_2_125_3_255_11_255_12_255_13_255_4_-1_6_1013_7_1_15_1_18_0_8_1"
    "|1_40_2_125_3_255_11_255_12_255_13_255_4_-1_6_1014_7_1_15_1_18_0_8_1"
    "|1_0_2_125_3_255_11_255_12_255_13_255_4_-1_6_1005_5_1_7_1_15_1_18_0_8_1"
    "|1_0_2_200_3_255_11_255_12_255_13_255_4_-1_6_1006_5_1_7_1_15_1_18_0_8_1,"
    "kA13,0,kA15,0,kA16,0,kA14,,kA6,0,kA7,0,kA25,0,kA17,0,kA18,0,kS39,0,"
    "kA2,0,kA3,0,kA8,0,kA4,0,kA9,0,kA10,0,kA22,0,kA23,0,kA24,0,kA27,1,"
    "kA40,1,kA48,1,kA41,1,kA42,1,kA28,0,kA29,0,kA31,1,kA32,1,kA36,0,"
    "kA43,0,kA44,0,kA45,1,kA46,0,kA47,0,kA33,1,kA34,1,kA35,0,kA37,1,"
    "kA38,1,kA39,1,kA19,0,kA26,0,kA20,0,kA21,0,kA11,0;"
)

def obj(oid, x, y, extra=""):
    s = f"1,{oid},2,{x},3,{y}"
    if extra: s += "," + extra
    return s + ";"

def block_row(x0, x1, y):
    return "".join(obj(1, x, y) for x in range(x0, x1 + 1, 30))

def slope_descent_level():
    """Flat high runway, then long 30x30-slope descent, then flat low floor."""
    parts = [HEADER]
    # runway: blocks centered y=330 (surface at 345), x=15..315
    parts.append(block_row(15, 315, 330))
    # descent: obj 289 unrotated ascends left-to-right; for descent in travel
    # direction use flipX (key 4,1) so surface descends left-to-right.
    # first slope continues from runway surface y=345 at x=345: center y=330
    x, y = 345, 330
    for i in range(10):
        parts.append(obj(289, x, y, "4,1"))
        x += 30; y -= 30
    # low floor: surface at 345-300=45 -> blocks centered y=30, x from last+30
    parts.append(block_row(x + 30, x + 600, 30))
    # also fill beneath runway/floor so no visual holes (optional, skip)
    return "".join(parts)

def slope_ascent_level():
    """Flat low runway then long ascent via unrotated 289 (ascends L-to-R)."""
    parts = [HEADER]
    parts.append(block_row(15, 315, 30))
    x, y = 345, 30
    for i in range(10):
        parts.append(obj(289, x, y))
        x += 30; y += 30
    parts.append(block_row(x + 30, x + 600, 330))
    return "".join(parts)

def spike_row_level():
    """Flat floor with single spikes spaced 300 apart: hitbox measurement."""
    parts = [HEADER]
    parts.append(block_row(15, 3300, 30))
    for x in (600, 900, 1200, 1500, 1800, 2100):
        parts.append(obj(8, x, 45))  # spike id 8, sitting on floor surface 45+?
    return "".join(parts)

def ship_corridor_level():
    """Ship portal at start, long flat floor+ceiling corridor."""
    parts = [HEADER]
    parts.append(obj(13, 165, 90))  # ship portal id 13
    parts.append(block_row(15, 3000, 30))   # floor surface at 45
    parts.append(block_row(15, 3000, 330))  # ceiling
    return "".join(parts)

def encode_level_string(s):
    return base64.b64encode(gzip.compress(s.encode())).decode().replace('+', '-').replace('/', '_')

LEVELS = {
    "slope-descent-test": slope_descent_level(),
    "slope-ascent-test": slope_ascent_level(),
    "spike-row-test": spike_row_level(),
    "ship-corridor-test": ship_corridor_level(),
}

if __name__ == "__main__":
    import sys, os
    outdir = sys.argv[1] if len(sys.argv) > 1 else "/tmp/testlevels"
    os.makedirs(outdir, exist_ok=True)
    for name, lv in LEVELS.items():
        open(f"{outdir}/{name}.lvlstr", "w").write(lv)
        open(f"{outdir}/{name}.k4", "w").write(encode_level_string(lv))
        print(f"{name}: {len(lv)} chars, {lv.count(';')-1} objects")
