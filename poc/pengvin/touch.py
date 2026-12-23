"""Map a completed gesture from the mod's image to display zero."""
import re
import struct
import subprocess

# The size of every picture that the mod receives; live.rs has the same.
WIDTH, HEIGHT = 576, 1024
PACKET = struct.Struct("!5H")


def map_point(x, y, w, h):
    if not (0 <= x < WIDTH and 0 <= y < HEIGHT):
        return None
    if w > h:
        # A landscape picture is stored on its side: its left edge is at the top.
        return y*w//HEIGHT, (WIDTH-1-x)*h//WIDTH
    return x*w//WIDTH, y*h//HEIGHT


def dispatch(adb, packet):
    x, y, end_x, end_y, duration = PACKET.unpack(packet)
    if max(x,end_x)>=WIDTH or max(y,end_y)>=HEIGHT or duration>2000:
        return
    dump = subprocess.check_output(adb + ["shell","dumpsys","input"], timeout=2)
    sizes = set(re.findall(rb"Viewport INTERNAL: displayId=0,[^\n]*?logicalFrame=\[0, 0, (\d+), (\d+)\][^\n]*?isActive=\[1\]", dump))
    if len(sizes)!=1:
        return
    w,h = map(int,sizes.pop())
    if min(w,h)<=0:
        return
    start,end = map_point(x,y,w,h),map_point(end_x,end_y,w,h)
    if start is None or end is None:
        return
    if max(abs(x-end_x),abs(y-end_y))<=4 and duration<400:
        action = ["tap",*start]
    else:
        action = ["swipe",*start,*end,max(50,duration)]
    subprocess.run(adb+["shell","input","-d","0",*map(str,action)], timeout=4, check=True)
