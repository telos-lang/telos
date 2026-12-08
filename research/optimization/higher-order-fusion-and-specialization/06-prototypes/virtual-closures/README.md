# Prototype specification — closure/environment elimination

State: deferred research lane. Do not implement before target/body specialization is qualified.

## Why this is separate

Known callback target does not imply removable runtime environment.

Current Telos Block/Closure state can carry:
- shared upvalue cells;
- home-frame token;
- lexical class;
- super anchor;
- foreign receiver guard;
- intrinsic context;
- runtime type environment;
- runtime conformance environment.

## Staged elimination

### V0 — target known, block retained

Use target knowledge only for specialization/profitability. Preserve ordinary block representation.

### V1 — zero-capture/no-context block

For a proven nonescaping block with:
- no upvalues;
- no non-local return;
- no lexical/super/intrinsic context use;
- no required runtime type/conformance environment;
- no observable block identity,

allow body specialization without materializing ClosureObject/BlockObject.

### V2 — immutable captures

Project immutable captures into explicit worker parameters. Preserve evaluation order and values, not upvalue-cell identity, only when analysis proves the cell is unnecessary.

### V3 — scalarized aggregate captures

Delegate immutable tuple/record/data capture decomposition to IASR. HOF supplies the capture constituents; IASR owns virtual product representation.

### V4 — harder contexts

Shared mutable captures, fiber-relative open cells, non-local return, escaping blocks and context-dependent lexical/generic evidence require either retained runtime representation or a stronger explicit environment/control representation.

## Measurement gate

Do not infer closure elimination from faster timing. Structural acceptance must count:
- Closure opcode/materialization;
- total allocations;
- callback frames;
- upvalue reads/writes where applicable.

E001 should establish V1's target; E002 should establish V2's target.
