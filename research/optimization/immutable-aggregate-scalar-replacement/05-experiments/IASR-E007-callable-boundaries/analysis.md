# E007 analysis

Current exact/resolved call selection and the physical ABI are separate. The VM still receives receiver/arguments as Values and returns one Value.

T0022/T0026 should be tested first on direct exact calls because caller-provided virtual result destinations can remove product boundaries without an ABI change.

Bound family/callable cases should be attributed separately. If target identity can be devirtualized, product propagation may become an inlining problem. If a hot exact non-inline boundary remains after that wave, T0031 becomes a justified candidate.

Source capture is T0152; synthetic while fallback has the narrower compiler-generated leaf-upvalue bridge described by E010.
