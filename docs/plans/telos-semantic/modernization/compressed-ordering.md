# Eighth pass — compressed canonical ordering

## Representation

The previous normalization path used legacy recursive strings even for sorting two distinct shared DAGs. TypeKeyCodec<K> now defines the canonical framing grammar once, using atom(String) and frame(String,List<K>) callables. TypeStore instantiates it for compact local String keys (child IDs), lazy legacy String rendering (child encodings), and CanonicalOrderKey (compressed atom/frame graphs). Type/row compressed keys are cached by canonical ID within one store. Wrapper frames are retained only as graph nodes; cached child keys are referenced, never recursively copied. A factory-local serial permits fast equality for shared graph nodes; it never determines order. Do not compare keys from different factories or expose their serial as canonical identity.

Legacy frame layout: tag + "{" + each decimal UTF-8 byte length + ":" + payload + "}". Exact expanded length is stored as decimal text, not machine Int; addLength performs carry addition on digits. Every frame adds its actual tag and brace lengths, each decimal prefix length, colon, and child's exact length. This is intentionally compiler-specific arithmetic, not a general bigint library. For normal shallow nodes it has overhead; profile before introducing a small-length fast path. The comparison is exact within the typed grammar:
1. Identical factory serial => equal.
2. Compare head (atom bytes or tag plus opening brace). Current frame heads are prefix-free; mixed atom/frame alternatives at comparable positions have disjoint first bytes. Arbitrary text occurs only inside homogeneous atom slots.
3. Same frame head: compare each paired child's decimal length **including the colon**, lexically (not numerically), then compare payload recursively if lengths match.
4. If all shared parts match, the shorter frame's closing brace sorts after the longer frame's next length digit.
5. Equal atom bytes or all equal frame parts => equal. No hash collision risk, no allocation-ID ordering. Any new grammar alternative must preserve the head/position invariant or extend the comparator to exact generic byte-stream comparison.

The local interning key and legacy renderer retain the same tag and framing rules. Union/intersection orderedMembers now sorts by compressed keys through BTreeMap. Explicit canonicalKey still materializes expanded strings and may exhaust memory; bounded rendering/streaming external serialization remains separate. This is not a claim of unconditionally linear runtime: graph construction allocates wrapper nodes and decimal length strings, and comparison can recurse down long distinct paths. Shared descendant serials skip common subgraphs. Deep stack limits, cache retention, exact comparator qualification and performance are still open.

## Tests

Differentially compare every ordered pair of bounded representative nodes against canonicalKey.compareBytes: primitives, nominal arities, declaration and parameter IDs, tuple labels/remainders, callable rest lanes, record presence/row tails, union/intersection, existential. Include multibyte UTF-8, delimiter-like labels, prefix lengths 9/10/99/100, same-tag unequal arities, and allocation-order permutations. A depth-96 pair of distinct binary shared DAGs must normalize a nontrivial union and intersection without rendering their encodings; lengths exceed a 64-bit integer. Add randomized bounded DAG differential checks and a qualified benchmark measuring graph/cache allocations and comparator calls. No Telos execution claimed.

Ninth pass: comparison uses an explicit continuation stack, and bounded rendering is available for type and row encodings. See [bounded products](bounded-products.md). Compressed graph construction remains recursive; legacy unbounded APIs remain available for compatibility.
