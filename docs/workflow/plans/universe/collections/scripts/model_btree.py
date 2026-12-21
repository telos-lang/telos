#!/usr/bin/env python3
"""Deterministic structural B-tree insertion model.

This is planning evidence only. It models height, splits, occupancy and key
comparisons for candidate minimum degrees. It is not a Telos performance model.
"""

from __future__ import annotations

from dataclasses import dataclass
import argparse
import random


@dataclass
class Counters:
    comparisons: int = 0
    splits: int = 0
    nodes: int = 1


class Node:
    __slots__ = ("keys", "children", "leaf")

    def __init__(self, leaf: bool = True) -> None:
        self.keys: list[int] = []
        self.children: list[Node] = []
        self.leaf = leaf


class BTree:
    def __init__(self, minimum_degree: int, search: str) -> None:
        if minimum_degree < 2:
            raise ValueError("minimum degree must be >= 2")
        self.t = minimum_degree
        self.max_keys = 2 * minimum_degree - 1
        self.search = search
        self.root = Node()
        self.c = Counters()

    def _lower_bound(self, keys: list[int], key: int) -> int:
        if self.search == "linear":
            for i, current in enumerate(keys):
                self.c.comparisons += 1
                if current >= key:
                    return i
            return len(keys)

        lo, hi = 0, len(keys)
        while lo < hi:
            mid = (lo + hi) // 2
            self.c.comparisons += 1
            if keys[mid] < key:
                lo = mid + 1
            else:
                hi = mid
        return lo

    def _split_child(self, parent: Node, index: int) -> None:
        t = self.t
        left = parent.children[index]
        right = Node(left.leaf)
        self.c.nodes += 1
        self.c.splits += 1

        median = left.keys[t - 1]
        right.keys = left.keys[t:]
        left.keys = left.keys[: t - 1]

        if not left.leaf:
            right.children = left.children[t:]
            left.children = left.children[:t]

        parent.keys.insert(index, median)
        parent.children.insert(index + 1, right)

    def insert(self, key: int) -> None:
        root = self.root
        if len(root.keys) == self.max_keys:
            new_root = Node(False)
            new_root.children.append(root)
            self.root = new_root
            self.c.nodes += 1
            self._split_child(new_root, 0)
            self._insert_nonfull(new_root, key)
        else:
            self._insert_nonfull(root, key)

    def _insert_nonfull(self, node: Node, key: int) -> None:
        index = self._lower_bound(node.keys, key)
        if node.leaf:
            node.keys.insert(index, key)
            return

        child = node.children[index]
        if len(child.keys) == self.max_keys:
            self._split_child(node, index)
            self.c.comparisons += 1
            if key > node.keys[index]:
                index += 1
        self._insert_nonfull(node.children[index], key)

    def height(self) -> int:
        height = 0
        node = self.root
        while not node.leaf:
            height += 1
            node = node.children[0]
        return height


def workload(n: int, order: str, seed: int) -> list[int]:
    values = list(range(n))
    if order == "descending":
        values.reverse()
    elif order == "random":
        random.Random(seed).shuffle(values)
    elif order != "ascending":
        raise ValueError(order)
    return values


def run(n: int, degree: int, search: str, order: str, seed: int) -> dict[str, object]:
    tree = BTree(degree, search)
    for value in workload(n, order, seed):
        tree.insert(value)
    max_keys = tree.max_keys
    occupancy = n / (tree.c.nodes * max_keys)
    return {
        "n": n,
        "max_keys": max_keys,
        "search": search,
        "order": order,
        "height": tree.height(),
        "nodes": tree.c.nodes,
        "splits": tree.c.splits,
        "comparisons": tree.c.comparisons,
        "cmp_per_insert": tree.c.comparisons / n,
        "occupancy": occupancy,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--sizes", default="1000,10000")
    parser.add_argument("--max-keys", default="7,15,31,63")
    parser.add_argument("--seed", type=int, default=20261130)
    args = parser.parse_args()

    sizes = [int(x) for x in args.sizes.split(",")]
    max_keys_values = [int(x) for x in args.max_keys.split(",")]
    degrees = []
    for max_keys in max_keys_values:
        if max_keys < 3 or max_keys % 2 == 0:
            raise SystemExit("--max-keys values must be odd and >= 3")
        degrees.append((max_keys + 1) // 2)

    print("# planning-only structural model; not runtime performance evidence")
    print(f"# seed={args.seed}")
    print("n,max_keys,search,order,height,nodes,splits,comparisons,cmp_per_insert,occupancy")
    for n in sizes:
        for degree in degrees:
            for search in ("linear", "binary"):
                for order in ("ascending", "descending", "random"):
                    r = run(n, degree, search, order, args.seed)
                    print(
                        f"{r['n']},{r['max_keys']},{r['search']},{r['order']},"
                        f"{r['height']},{r['nodes']},{r['splits']},{r['comparisons']},"
                        f"{r['cmp_per_insert']:.3f},{r['occupancy']:.3f}"
                    )


if __name__ == "__main__":
    main()
