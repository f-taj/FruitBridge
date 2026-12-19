"""Map a completed gesture from the 512x1024 letterboxed image to display zero."""
import re
import struct
import subprocess

PACKET = struct.Struct("!5H")


def map_point(x, y, w, h):
    scale = min(512 / w, 1024 / h)
    width, height = round(w * scale), round(h * scale)
    x -= (512 - width) // 2
    y -= (1024 - height) // 2
    if 0 <= x < width and 0 <= y < height:
        return min(w-1, x*w//width), min(h-1, y*h//height)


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
