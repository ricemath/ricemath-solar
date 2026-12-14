"""Merge the printed results found in dump.txt into outputs.json."""
import json
import re

HERE = "docs/worker-notes/"
text = open(HERE + "dump.txt").read()
out = {int(k): v for k, v in json.load(open(HERE + "outputs.json")).items()}
for m in re.finditer(r"@@(\d+)\n(.*?)@@end ([^\n]*)\n", text, re.S):
    out[int(m[1])] = m[2]
    print("got", m[1], repr(m[2]), m[3][:30])
json.dump(out, open(HERE + "outputs.json", "w"))
