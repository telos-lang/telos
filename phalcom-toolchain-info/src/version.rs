use crate::{BuildMetadata, GenerationManifest, InstalledGeneration};
use std::path::Path;

/// Renders the shared human-readable version layout used by both command-line tools.
pub fn render_version_report(
    tool: &str,
    version: &str,
    universe_mode: &str,
    build: &BuildMetadata,
    generation: Option<&InstalledGeneration>,
    verbose: bool,
) -> String {
    let mut output = format!("{tool} {version}\nBuilt at: {}\nUniverse: {universe_mode}\n", build.built_at);
    if !verbose {
        return output;
    }

    match generation {
        Some(generation) => render_generation_details(&mut output, &generation.manifest, &generation.root),
        None => render_unmanaged_details(&mut output, tool, version, build),
    }
    output
}

fn render_generation_details(output: &mut String, manifest: &GenerationManifest, root: &Path) {
    output.push_str(&format!("Archon version: {}\n", manifest.versions.archon));
    output.push_str(&format!("Telos version: {}\n", manifest.versions.telos));
    output.push_str(&format!("Toolchain version: {}\n", manifest.versions.toolchain));
    output.push_str(&format!("Archon digest: {}\n", manifest.digests.archon));
    output.push_str(&format!("Telos digest: {}\n", manifest.digests.telos));
    output.push_str(&format!("Universe component digest: {}\n", manifest.digests.universe_component));
    output.push_str(&format!("Universe artifact digest: {}\n", manifest.digests.universe_artifact));
    output.push_str(&format!("Generation digest: {}\n", manifest.digests.generation));
    output.push_str(&format!("Compatibility digest: {}\n", manifest.digests.compatibility));
    output.push_str(&format!("Source revision: {}\n", manifest.source_revision));
    output.push_str(&format!("Host target: {}\n", manifest.host));
    output.push_str(&format!("Installed path: {}\n", root.display()));
}

fn render_unmanaged_details(output: &mut String, tool: &str, version: &str, build: &BuildMetadata) {
    let (archon, telos) = match tool {
        "archon" => (version, "unavailable"),
        "telos" => ("unavailable", version),
        _ => ("unavailable", "unavailable"),
    };
    output.push_str(&format!("Archon version: {archon}\n"));
    output.push_str(&format!("Telos version: {telos}\n"));
    output.push_str("Toolchain version: unavailable (not running from a published generation)\n");
    output.push_str("Archon digest: unavailable\n");
    output.push_str("Telos digest: unavailable\n");
    output.push_str("Universe component digest: unavailable\n");
    output.push_str("Universe artifact digest: unavailable\n");
    output.push_str("Generation digest: unavailable\n");
    output.push_str("Compatibility digest: unavailable\n");
    output.push_str("Universe digest: unavailable\n");
    output.push_str(&format!("Source revision: {}\n", build.source_revision));
    output.push_str(&format!("Host target: {}\n", build.host));
    output.push_str("Installed path: unavailable\n");
}

#[cfg(test)]
mod tests {
    use super::render_version_report;
    use crate::BuildMetadata;

    #[test]
    fn basic_report_is_labeled_and_retains_universe_mode() {
        let report = render_version_report(
            "archon",
            "0.1.0",
            "live",
            &BuildMetadata {
                built_at: "2026-10-27T00:00:00Z".into(),
                source_revision: "abc".into(),
                host: "x86_64-test".into(),
            },
            None,
            false,
        );
        assert_eq!(report, "archon 0.1.0\nBuilt at: 2026-10-27T00:00:00Z\nUniverse: live\n");
    }

    #[test]
    fn unmanaged_verbose_report_marks_generation_fields_unavailable() {
        let report = render_version_report(
            "telos",
            "0.1.0",
            "embedded",
            &BuildMetadata {
                built_at: "2026-10-27T00:00:00Z".into(),
                source_revision: "unknown".into(),
                host: "x86_64-test".into(),
            },
            None,
            true,
        );
        assert!(report.contains("Telos version: 0.1.0"));
        assert!(report.contains("Toolchain version: unavailable"));
        assert!(report.contains("Source revision: unknown"));
        assert!(report.contains("Host target: x86_64-test"));
    }
}
