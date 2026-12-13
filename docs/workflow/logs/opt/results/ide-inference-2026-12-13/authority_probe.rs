//! Compare existing semantic constructors on the same source batch.
//! This harness is separate from the server. It makes no performance claims.
use std::path::Path;
use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation as Mutation};
use telos_semantic::{SemanticWorkspaceSession, canonical_image::canonical_universe_formal_image, identity::WorkspaceId};

fn location(path: &Path) -> SourceLocation {
    let canonical = path.canonicalize().unwrap();
    SourceLocation {
        source_id: SourceId(canonical.to_string_lossy().into()),
        display_path: canonical,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let fixture = args.next().unwrap();
    let path = Path::new(&fixture).canonicalize().unwrap();
    let original = std::fs::read_to_string(&path).unwrap();
    let (anchor, var) = if fixture.ends_with("rational.telos") {
        ("    let mut x = if a < 0", "a")
    } else {
        ("    if major < 0 or minor < 0 or patch < 0 {", "major")
    };
    assert!(original.contains(anchor));
    let disk: Vec<_> = args.collect();
    for image in [false, true] {
        println!("image={image} files={}", disk.len());
        let mut session = if image {
            let Ok(image) = canonical_universe_formal_image() else {
                println!("image unavailable");
                return;
            };
            SemanticWorkspaceSession::from_image(WorkspaceId::from_raw(1), image.clone())
        } else {
            SemanticWorkspaceSession::new()
        };
        let batch = disk.iter().map(|p| Mutation::SetDiskSnapshot {
            source: location(Path::new(p)),
            text: std::fs::read_to_string(p).unwrap().into(),
            revision: SourceRevision(1),
            recovered_program: None,
        });
        match session.apply_module_mutations_with_deep_modules(batch, Default::default()) {
            Ok(r) => println!("scan diagnostics={}", r.snapshot.all_diagnostics().count()),
            Err(error) => {
                println!("scan failed {error:?}");
                continue;
            }
        }
        for (i, op) in ["+", "<", "+"].into_iter().enumerate() {
            let text = original.replacen(anchor, &format!("    let hintValue = {var} {op} 1\n{anchor}"), 1);
            let offset = text.find("hintValue").unwrap();
            let overlay = Mutation::SetOverlay {
                source: location(&path),
                text: text.into(),
                revision: SourceRevision(i as u64 + 2),
                recovered_program: None,
            };
            match session.apply_module_mutations([overlay]) {
                Err(error) => {
                    println!("overlay failed {error:?}");
                    break;
                }
                Ok(r) => {
                    let snap = r.snapshot;
                    let module = snap.module_for_display_path(&path).unwrap();
                    let hints = snap.editor().type_hints(module, (offset..offset + 9).into());
                    println!(
                        "{op} diagnostics={} in_file={} hints={}",
                        snap.all_diagnostics().count(),
                        snap.diagnostics_for(module).unwrap_or(&[]).len(),
                        hints.len()
                    );
                    for h in hints {
                        println!("offset={} formal={:.200?}", h.insertion_offset, h.formal);
                    }
                    for d in snap.all_diagnostics().take(2) {
                        println!("{:?} {}", d.code, d.message);
                    }
                }
            }
        }
    }
}
