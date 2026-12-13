"""Count checker calls from the retained Ecom experiment by actual request identity."""
from collections import Counter
from pathlib import Path
import json
import re

root = Path(__file__).resolve().parent
for log in ["standalone-after.txt", "standalone-stability.txt"]:
    text = (root / log).read_text()
    assert "test result: ok. 3 passed" in text
    print(log)
    for step in ["body", "revert"]:
        count = int(re.search(rf"^Ecom {step} Updated .* providers=(\d+)", text, re.M)[1])
        rows = re.findall(rf"^{step} checker_ns=(\d+) tags=(.+)$", text, re.M)
        assert len(rows) == count
        keys = Counter()
        modules = Counter()
        families = Counter()
        times = Counter()
        for duration, tags in rows:
            request = json.loads(tags)
            key = request["callable_key"]
            family = request["body_family"]
            module = re.search(r"path: ([^ }}]+)", key)[1]
            keys[key] += 1
            modules[module] += 1
            families[family] += 1
            times[family] += int(duration)
        print(step, count, "unique", len(keys), "repeats", count-len(keys),
              "modules", len(modules), "outside manufacturing", count - modules["manufacturing"])
        for family, n in sorted(families.items()):
            print(" ", family, n, "summed checker ms", round(times[family] / 1e6, 3))
        print(" ", dict(sorted(modules.items())))
