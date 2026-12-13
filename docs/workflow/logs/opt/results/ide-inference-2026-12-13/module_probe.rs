//! Replay filesystem batches at the public module boundary, without the LSP.
use std::path::Path;
use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceModuleSession, WorkspaceSourceBatchMutation};

fn main() {
    let mut session = WorkspaceModuleSession::new();
    for (i, batch) in std::env::args().skip(1).enumerate() {
        let mutations = batch.split(',').map(|name| {
            let path = Path::new(name).canonicalize().unwrap();
            let text = std::fs::read_to_string(&path).unwrap().into();
            let source = SourceLocation {
                source_id: SourceId(path.to_string_lossy().into()),
                display_path: path,
            };
            WorkspaceSourceBatchMutation::SetDiskSnapshot {
                source,
                text,
                revision: SourceRevision(i as u64 + 1),
                recovered_program: None,
            }
        });
        let update = session.apply_batch(mutations).expect("module batch");
        println!(
            "batch {} sources={} blocked={} diagnostics={} identities={}",
            i + 1,
            update.sources.len(),
            update.blocked_modules.len(),
            update.diagnostics.values().map(Vec::len).sum::<usize>(),
            update.identity_changes.len()
        );
        for (id, row) in session.sources() {
            let path = row.location.display_path.to_string_lossy();
            if ["diagnostic", "any", "collection"].iter().any(|name| path.ends_with(name)) {
                println!(
                    "{} => {:?} {:?} linked={} blocked={}",
                    path,
                    id,
                    row.kind,
                    update.linked.modules.get(id).is_some(),
                    update.blocked_modules.contains(id)
                );
            }
        }
        for (id, diagnostics) in update.diagnostics.iter().filter(|(_, ds)| !ds.is_empty()).take(4) {
            println!("{id:?} {}", format!("{:?}", diagnostics[0]).chars().take(380).collect::<String>());
        }
    }
}
