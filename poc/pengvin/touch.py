"""Map a completed gesture from the 512x1024 image to display zero."""
import re
import struct
import subprocess

PACKET = struct.Struct("!5H")


def map_point(x, y, w, h):
    if not (0 <= x < 512 and 0 <= y < 1024):
        return None
    if w > h:
        # A landscape picture is stored on its side: its left edge is at the top.
        return y*w//1024, (511-x)*h//512
    return x*w//512, y*h//1024


def dispatch(adb, packet):
    x, y, end_x, end_y, duration = PACKET.unpack(packet)
    if max(x,end_x)>=512 or max(y,end_y)>=1024 or duration>2000:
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
