#!/usr/bin/env python3
"""RE tooling only: 1 s frames of the original's ending (InterludeScreen)
with the counter each was taken at, and nothing taking the window's focus
(the counter freezes while the app is inactive; story-screens.md#interlude-the-ending).

  sudo python3 tools/orig_mem.py PID ending_log=OUT,SECONDS
      (the counter log: "walltime counter fade" per counter change, after
      "lost N ids" and "owned <hex>" lines)
  python3 tools/ending_frames.py shots DIR SECONDS [INTERVAL]
      screenshot the game window (tools/orig_shot.sh) every INTERVAL s
      (default 1) to DIR/fNNN.png, logging "name t0 t1" to DIR/times.txt
  python3 tools/ending_frames.py match DIR COUNTERLOG
      print "name counter fade" per frame (the counter at the shot's midpoint)
"""
import bisect
import subprocess
import sys
import time

mode = sys.argv[1]
if mode == "shots":
    d, secs = sys.argv[2], float(sys.argv[3])
    step = float(sys.argv[4]) if len(sys.argv) > 4 else 1.0
    start = time.time()
    with open(f"{d}/times.txt", "w") as o:
        for i in range(int(secs / step) + 1):
            time.sleep(max(0.0, start + i * step - time.time()))
            name = f"f{i:03d}"
            t0 = time.time()
            subprocess.run(["tools/orig_shot.sh", f"{d}/{name}.png"], check=False)
            o.write(f"{name} {t0:.4f} {time.time():.4f}\n")
            o.flush()
elif mode == "match":
    d, log = sys.argv[2], sys.argv[3]
    ts, cs, fs = [], [], []
    for line in open(log):
        p = line.split()
        if p[0] not in ("lost", "owned"):
            ts.append(float(p[0]))
            cs.append(int(p[1]))
            fs.append(p[2])
    for line in open(f"{d}/times.txt"):
        name, t0, t1 = line.split()
        mid = (float(t0) + float(t1)) / 2
        i = bisect.bisect_right(ts, mid) - 1
        print(name, cs[i] if i >= 0 else -1, fs[i] if i >= 0 else 0)
