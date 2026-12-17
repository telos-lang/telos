/**
 * Java baselines for arm-indexed interception in Telos.
 *
 * <p>The package compares a reflective proxy, a reflective proxy with explicit
 * result validation, a statically typed decorator, and a typed operation algebra
 * using the same heterogeneous build service. The workload is intentionally
 * deterministic and in-process: it isolates type contracts and mediation rather
 * than the mechanics of compilation or distributed execution.
 *
 * <p>See {@link aegis.Main} for executable witnesses and {@link aegis.Domain}
 * for the shared application model.
 */
package aegis;
