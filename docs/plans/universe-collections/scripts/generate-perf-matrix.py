#!/usr/bin/env python3
from __future__ import annotations

import csv
import itertools
import sys

SIZES = [16, 64, 1_000, 10_000]
CAPACITIES = [7, 15, 31, 63]
SEARCH = ["linear", "binary", "hybrid"]
KEYS = ["Int", "String", "UserOrd"]
OPS = ["lookup_hit", "lookup_miss", "insert", "remove", "lower_bound", "range_10pct"]
ORDERS = ["ascending", "descending", "shuffled17"]


def main() -> int:
    writer = csv.writer(sys.stdout)
    writer.writerow([
        "case_id",
        "size",
        "max_keys",
        "search_policy",
        "key_type",
        "operation",
        "input_order",
    ])

    case = 1
    for size, capacity, search, key_type, operation, order in itertools.product(
        SIZES, CAPACITIES, SEARCH, KEYS, OPS, ORDERS
    ):
        writer.writerow([
            f"btree-{case:05d}",
            size,
            capacity,
            search,
            key_type,
            operation,
            order,
        ])
        case += 1

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
