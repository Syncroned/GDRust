#!/usr/bin/env python3
"""Extract factual object collision metadata from local reverse-engineering references.

Inputs are intentionally not vendored:
- gd-level-viewer/index.html: HIT_TABLE distilled from GameObject::customSetup behavior
- gdplayer-source/assets/object.json: user-supplied sprite/object metadata for base dimensions
"""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
viewer = root.parent / "gd-level-viewer" / "index.html"
objects_path = root.parent / "gdplayer-source" / "assets" / "object.json"
out_path = root / "crates" / "sim" / "data" / "object_hitboxes.json"

source = viewer.read_text()
start = source.index("const HIT_TABLE = ") + len("const HIT_TABLE = ")
end = source.find(";\n", start)
hit_table = json.loads(source[start:end])
object_meta = json.loads(objects_path.read_text())

out = {}
for oid, meta in object_meta.items():
    try:
        int(oid)
    except ValueError:
        continue
    hit = hit_table.get(oid)
    base_sprite = None
    for sprite in meta.get("sprites") or []:
        if sprite.get("role") == "base":
            base_sprite = sprite
            break
    if base_sprite is None and meta.get("sprites"):
        base_sprite = meta["sprites"][0]
    if base_sprite:
        sprite_w, sprite_h = base_sprite.get("w"), base_sprite.get("h")
    elif meta.get("children"):
        child = meta["children"][0]
        sprite_w, sprite_h = child.get("content_x"), child.get("content_y")
    else:
        sprite_w = sprite_h = None
    out[oid] = [
        hit[0] if hit else meta.get("object_type", 7),
        hit[1] if hit else 1,
        hit[2] if hit else 1,
        (hit[3] if hit and hit[3] is not None else sprite_w) or 30,
        (hit[4] if hit and hit[4] is not None else sprite_h) or 30,
        hit[5] if hit else 0,
        hit[6] if hit else 0,
    ]
for oid, hit in hit_table.items():
    if oid not in out:
        out[oid] = [hit[0], hit[1], hit[2], hit[3] or 30, hit[4] or 30, hit[5], hit[6]]
# Machine-oracle circular-radius corrections: object-memory extraction of the translated 2.2
# executable (radius float at object+0x38c) establishes exact circular hazard radii that the
# viewer reference table records as zero. Values below are oracle-extracted; all other nonzero
# radius entries already match the oracle exactly.
ORACLE_RADII = {
    "89": 10.8, "98": 9.0, "183": 10.8, "184": 10.2, "185": 9.0, "187": 10.8, "188": 9.0,
    "398": 9.6, "399": 9.0, "676": 10.2, "677": 9.6, "679": 10.8, "680": 9.0, "741": 10.8,
    "742": 9.0, "1706": 10.8, "1707": 9.0, "1709": 9.6, "1710": 9.0, "1735": 10.2, "1736": 9.6,
}
for oid, radius in ORACLE_RADII.items():
    if oid in out:
        out[oid][5] = radius

out_path.write_text(json.dumps(out, separators=(",", ":"), sort_keys=True))
print(f"wrote {len(out)} object hitbox records to {out_path}")
