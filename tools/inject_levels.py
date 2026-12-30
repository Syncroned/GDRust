"""Write a CCLocalLevels.dat containing the crafted physics test levels.

Format (per gdlib docs): XML plist with shortened tags -> gzip -> base64 ->
XOR every byte with 0x0b.
"""
import base64, gzip, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_test_level import LEVELS, encode_level_string

def level_entry(name, level_string):
    k4 = encode_level_string(level_string)
    return (
        "<dict>"
        "<k>kCEK</k><i>4</i>"
        f"<k>k2</k><s>{name}</s>"
        f"<k>k4</k><s>{k4}</s>"
        "<k>k5</k><s>devin</s>"
        "<k>k101</k><s>0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0</s>"
        "<k>k11</k><i>91807929</i>"
        "<k>k13</k><t />"
        "<k>k21</k><i>2</i>"
        "<k>k16</k><i>1</i>"
        "<k>k80</k><i>22</i>"
        "<k>k27</k><i>91807929</i>"
        "<k>k50</k><i>51</i>"
        "<k>k47</k><t />"
        "<k>kI1</k><r>0</r>"
        "<k>kI2</k><r>261</r>"
        "<k>kI3</k><r>1</r>"
        "<k>kI4</k><i>1</i>"
        "<k>kI6</k><d><k>0</k><s>0</s><k>1</k><s>0</s><k>2</k><s>0</s><k>3</k><s>0</s><k>4</k><s>0</s></d>"
        "</dict>"
    )

def build_dat():
    levels = "".join(
        f"<k>k_{i}</k>{level_entry(name, lv)}"
        for i, (name, lv) in enumerate(LEVELS.items())
    )
    xml = (
        '<?xml version="1.0"?><plist version="1.0" gjver="2.0"><dict>'
        f"<k>LLM_01</k><d><k>_isArr</k><t />{levels}</d>"
        "<k>LLM_02</k><i>51</i><k>LLM_03</k><d><k>_isArr</k><t /></d>"
        "</dict></plist>"
    )
    # encode: gzip -> base64 (urlsafe-ish per gdlib: standard then custom header trick
    # is only cosmetic — verify: gdlib strips/reinserts fixed gzip header bytes; using
    # plain gzip.compress produces equivalent valid gzip) -> xor 0x0b
    enc = base64.b64encode(gzip.compress(xml.encode())).replace(b'+', b'-').replace(b'/', b'_')
    return bytes(b ^ 0x0B for b in enc)

if __name__ == "__main__":
    data = build_dat()
    target = sys.argv[1] if len(sys.argv) > 1 else "/tmp/CCLocalLevels.dat"
    open(target, "wb").write(data)
    print(f"wrote {len(data)} bytes to {target}")
