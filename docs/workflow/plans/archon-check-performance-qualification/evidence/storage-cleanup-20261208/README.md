# Storage cleanup — 2026-12-08

Authorized selected cleanup of obsolete Rust incremental variants and superseded sessions, 18 historical debug binaries, abandoned cancellation sandbox, Graphify AST cache and historical snapshots, and Next.js output. Actual free space measured with df -k on Data volume before and after each stage (1 KiB blocks). No cargo clean, release target removal, dependency output deletion, sccache cleanup or Rust toolchain removal. No source changes or build execution. APFS clone sharing and concurrent system use mean allocated byte totals do not equal physical reclamation.

## Safety and preservation

The age-based audit was deliberately narrowed. Rust incremental variant metadata.rmeta hard links and unique matching executable timestamps map to successful Cargo fingerprint markers. Protect newest units for each crate/target/features/profile/rustflags/toolchain/config and their fingerprint dependency closure. Preserve all recent and ambiguous/unmapped variants. Delete only older positively identified superseded units, and older completed sessions after verifying the newest complete session in each retained variant. The manifest is regenerated and checked immediately before deletion; active build/process guard checked before each removal. 14 variants, 57 complete superseded generations removed, 104 variant directories retained. All surviving latest complete session checks passed. Current executable and dependency artifacts preserved; a pruned configuration may rebuild if requested again. Full recompilation not attempted.

Historical debug executable archives: 18 gzip files in ~/telos-perf-targets/benchmark-archive/debug-20261208, each decompressed byte stream SHA-256 checked before removing original; final compressed hashes verified. Manifest records original path, original SHA-256, archive SHA-256, mode and modification time. Current Archon and latest two historical baselines remain executable. All release binaries and original plus qualification Universe hashes match before and after. Restore an archived binary with gzip -dc <archive.gz> > <original-path>, verify SHA-256 against manifest, chmod +x (or original recorded mode). Do not overwrite existing executable.

Cancellation sandbox: 168 non-cache source/config files inventoried, 167 match worktree, unique WCA Archon.lock copied to sandbox-preserved before removal. Generated sandbox state discarded as authorized. Graphify AST cache and Next.js output checked ignored/untracked and no active jobs. Removed 14 dated Graphify snapshots through Dec 6; kept current root output and Dec 7 snapshot. Package .telos stores and research/benchmark evidence untouched. Temporary investigation directories and node_modules retained. No personal/system caches removed.

## Actual disk measurements

| Stage | Free GiB | Gain vs preceding stage GiB |
|---|---:|---:|
| before | 3.507 | +0.000 |
| after-variants | 10.569 | +7.062 |
| after-generations | 19.480 | +8.911 |
| after-compression | 22.625 | +3.145 |
| after-generated | 27.941 | +5.317 |
| final | 27.907 | -0.034 |

Net actual free space gain: 24.400 GiB (26.200 GB). Archived payload 4.327 -> 0.912 GiB. See summary.json, all stage df snapshots, plan manifests and protected.sha256.
