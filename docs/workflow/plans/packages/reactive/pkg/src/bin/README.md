# reactive.bin

[main.telos](main.telos) runs all smoke sizes by default. An explicit workload name selects a full [graph](graph_bench.telos) or [proxy](proxy_bench.telos) run. The standalone targets use the same [timer and assertions](harness.telos). The [mode comparison](attr_bench.telos) sends the same write through a signal, a proxy and an attributed property.

See [benchmark commands](../../bench/README.md).
