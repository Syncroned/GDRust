"""Low-latency keyboard input via XTest (python-xlib). ~1ms jitter vs 5-15ms xdotool."""
from Xlib import X, XK
from Xlib.display import Display
from Xlib.ext import xtest
import time

_disp = None
SPACE_KEYSYM = XK.XK_space

def disp():
    global _disp
    if _disp is None:
        _disp = Display()
    return _disp

def keycode(keysym=SPACE_KEYSYM):
    d = disp()
    return d.keysym_to_keycode(keysym)

def down(keysym=SPACE_KEYSYM):
    d = disp()
    xtest.fake_input(d, X.KeyPress, d.keysym_to_keycode(keysym))
    d.flush()

def up(keysym=SPACE_KEYSYM):
    d = disp()
    xtest.fake_input(d, X.KeyRelease, d.keysym_to_keycode(keysym))
    d.flush()

if __name__ == '__main__':
    # latency self-test: 100 down/up cycles
    t0 = time.time()
    for _ in range(100):
        down(); up()
    dt = (time.time()-t0)/100*1000
    print('avg down+up cycle ms:', round(dt,2))
