"""Validate the review index, not product compliance. Run with Python 3 from any directory."""
from collections import Counter
import csv
import json
from pathlib import Path
import re

here = Path(__file__).resolve().parent
root = here.parent
states = "verified missing unverified data-limited deviating".split()
for file in ("functional", "visual"):
    with (here / (file + ".csv")).open(encoding="utf-8", newline="") as fp:
        data = list(csv.reader(fp))[1:]
    index = {row[0]: row for row in data}
    assert len(index) == len(data)
    for row in data:
        assert len(row) == 7 and all(row), row
        for path, line in re.findall(r"([./\w-]+\.(?:md|html))#L(\d+)", row[1]):
            lines = (root / path).read_text(encoding="utf-8").splitlines()
            assert lines[int(line)-1].strip(), row[0]
    print(file, len(data), *states)
    for col in (5, 6):
        counts = Counter(row[col] for row in data)
        assert set(counts) <= set(states)
        print(["initial", "final"][col-5], *(counts[s] for s in states))
    if file == "functional":
        for key in ("SHELL", "ASK", "OBJECTIVES", "DASHBOARD"):
            src = (root.parent / "parity" / (key+".md")).read_text(encoding="utf-8")
            expected = {f"{key}-{n}" for n, line in enumerate(src.splitlines(), 1) if line.startswith("- L")}
            assert expected == {k for k in index if re.fullmatch(key+r"-\d+", k)}, key
        assert all(f"A{i}" in index for i in range(1, 8))
        assert all(f"R{i}" in index for i in range(1, 10))
        log = (here/"routes.txt").read_text(encoding="utf-8-sig")
        pages = re.findall(r"Directory round trip with draft preserved: (\w+)", log)
        assert len(set(pages)) == len(pages) == 22 and "5 passed; 0 failed" in log
        assert {"RETURN-"+p for p in pages} == {k for k in index if k.startswith("RETURN-")}
    else:
        assert all(f"R11-{i}-{mode}" in index for i in range(1,10) for mode in ("idle","thread"))
        assert all(f"P12.{i:02}" in index for i in range(1,9))
events = [json.loads(line) for line in (here/"replay.jsonl").read_text().splitlines()]
assert [event["event"] for event in events[-4:]] == ["FSDJump", "FSDTarget", "StartJump", "FSDJump"]
assert events[-2]["StarClass"] == "N"
assert sum(event.get("JumpDist", 0) for event in events) == 30
