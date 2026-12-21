# BinaryHeap plan

## Purpose

Provide a priority queue while serving as a focused `Ord` + indexed-storage benchmark.

## Target family

Likely mutable first:

```text
BinaryHeap<T |= Ord>
```

Potential persistent heap is a separate design and should not delay the essential mutable structure.

## Operations

- `size`
- `peek`
- `push`
- `pop`
- `replaceTop`
- `clear`
- iteration only with explicitly documented ordering semantics

## Architecture

Use growable contiguous storage and source-level sift-up/sift-down.

This exercises:

- repeated `Ord` calls;
- tight indexed loops;
- swap/move operations;
- bounds-check elimination;
- compiler inlining.

If BinaryHeap remains slow after generic storage and comparison specialization, that is strong evidence of a general language/runtime optimization gap.
