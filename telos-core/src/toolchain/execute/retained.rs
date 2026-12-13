//! Short-lived evidence linking a full dependency freeze to a root admission.

use super::{PlanExecutionError, RetainedPackageCheck, ValidatedBuildPlan, package_incremental_inputs};
use crate::incremental::{BuildReport, BuildRequest, GenerationManifest, IncrementalBuilder, ResolvedDependencyArtifact};
use crate::modules::PackageBuildOptions;
use crate::modules::package_executable::{DependencyArtifactSet, SharedDependencyArtifact};
use crate::toolchain::{BuildAction, CheckDisposition, OutputRequest, ProjectInputAuthority};
use std::path::PathBuf;
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::digest::ArtifactDigest;

pub(super) struct FrozenDependency {
    plan: ValidatedBuildPlan,
    state: PathBuf,
    dependencies: Vec<ResolvedDependencyArtifact>,
    manifest: GenerationManifest,
    artifact: SharedDependencyArtifact,
}

impl FrozenDependency {
    fn current(&self) -> Option<GenerationManifest> {
        let plan = self.plan.plan();
        let root = plan.project(plan.root)?;
        let ProjectInputAuthority::Source(source) = &root.input else { return None };
        let OutputRequest::FreezePackageArtifact { artifact } = &plan.outputs else {
            return None;
        };
        let request = BuildRequest {
            package_root: &source.source_root,
            package_name: root.package.name.clone(),
            package_namespace: Some(root.package.namespace.to_string()),
            package_version: root.package.version.clone(),
            profile: self.manifest.profile.clone(),
            state_dir: &self.state,
            projection: Some(artifact),
            dependencies: &self.dependencies,
            force_cold: false,
            producer_override: None,
        };
        IncrementalBuilder.retained_generation(&request, self.manifest.build_key, self.manifest.artifact_digest, self.artifact.as_bytes())
    }
}

impl RetainedPackageCheck<'_> {
    /// A canonical framework freeze can issue receipts in the selected
    /// toolchain. The ordinary path owns that mutable authority.
    pub fn requires_framework_build(name: &str, namespace: &str, source: &std::path::Path) -> bool {
        crate::modules::testing_framework_authority::framework_for_source(name, namespace, source).is_some()
    }

    /// Bind successful full freezes in dependency order to the bytes actually
    /// admitted by the preceding root check. A changed pointer or projection
    /// declines retention. No caller-provided status can authorize admission.
    pub fn bind_freezes(&mut self, builds: Vec<(ValidatedBuildPlan, PathBuf, BuildReport)>) -> bool {
        self.frozen = self.capture_freezes(builds);
        self.frozen.is_some()
    }

    fn capture_freezes(&self, builds: Vec<(ValidatedBuildPlan, PathBuf, BuildReport)>) -> Option<Vec<FrozenDependency>> {
        let (request, closure) = self.current.as_ref()?;
        let mut inputs = request
            .projects
            .iter()
            .filter_map(|node| match &node.input {
                ProjectInputAuthority::Artifact(input) => Some((input.path.clone(), (&node.package, input.digest))),
                _ => None,
            })
            .zip(closure.artifacts.iter())
            .collect::<Vec<_>>();
        if inputs.len() != builds.len() || !closure.receipts_match(self.universe) || !closure.sources_match() {
            return None;
        }
        let mut frozen = Vec::<FrozenDependency>::new();
        for (plan, state, report) in builds {
            let resolved = plan.plan();
            let root = resolved.project(resolved.root)?;
            let ProjectInputAuthority::Source(source) = &root.input else { return None };
            let OutputRequest::FreezePackageArtifact { artifact: path } = &resolved.outputs else {
                return None;
            };
            // A canonical framework build can issue a new receipt. Always
            // leave that obligation to the ordinary build path.
            if resolved.request.action != BuildAction::Build
                || resolved.toolchain != request.toolchain
                || resolved.universe != request.universe
                || Self::requires_framework_build(&root.package.name, root.package.namespace.as_str(), &source.source_root)
            {
                return None;
            }
            let index = inputs.iter().position(|((p, (package, _)), _)| p == path && *package == &root.package)?;
            let ((_, (_, header)), artifact) = inputs.swap_remove(index);
            if header != artifact.artifact_digest() || ArtifactDigest::digest(artifact.as_bytes()) != report.artifact_digest {
                return None;
            }
            // Derive @configuration and the ordered dependency identities from
            // the same immutable handles. Never reopen transitive artifacts.
            let mut previous = Vec::new();
            for node in &resolved.projects {
                if let ProjectInputAuthority::Artifact(input) = &node.input {
                    let dep = frozen.iter().find(|dep| {
                        matches!(&dep.plan.plan().outputs, OutputRequest::FreezePackageArtifact { artifact } if artifact == &input.path)
                            && dep.artifact.artifact_digest() == input.digest
                    })?;
                    previous.push(dep.artifact.clone());
                }
            }
            let (profile, dependencies) = package_incremental_inputs(
                &plan,
                &DependencyArtifactSet::new(previous),
                self.universe,
                &PackageBuildOptions::default(),
                source,
            );
            let view = TeloscContainerView::parse(artifact.as_bytes(), &self.limits).ok()?;
            let manifest = IncrementalBuilder.retained_generation(
                &BuildRequest {
                    package_root: &source.source_root,
                    package_name: root.package.name.clone(),
                    package_namespace: Some(root.package.namespace.to_string()),
                    package_version: root.package.version.clone(),
                    profile,
                    state_dir: &state,
                    projection: Some(path),
                    dependencies: &dependencies,
                    force_cold: false,
                    producer_override: None,
                },
                report.generation,
                report.artifact_digest,
                artifact.as_bytes(),
            )?;
            if manifest.source_digest != view.header().source_digest {
                return None;
            }
            frozen.push(FrozenDependency {
                plan,
                state,
                dependencies,
                manifest,
                artifact: artifact.clone(),
            });
        }
        Some(frozen)
    }

    /// Resume only after the caller has resolved the same ordered plans again.
    /// None means ordinary freeze/repair is required. An error is a check
    /// failure, never a cache miss.
    pub fn resume_if_current(
        &mut self,
        root: &ValidatedBuildPlan,
        plans: &[(ValidatedBuildPlan, PathBuf)],
        cancel: &telos_semantic::db::CancellationToken,
    ) -> Option<Result<CheckDisposition, PlanExecutionError>> {
        let (request, closure) = self.current.as_mut()?;
        let frozen = self.frozen.as_ref()?;
        let current = || frozen.iter().all(|dep| !cancel.is_cancelled() && dep.current().as_ref() == Some(&dep.manifest)) && !cancel.is_cancelled();
        if root.plan() != request
            || plans.len() != frozen.len()
            || !plans.iter().zip(frozen).all(|((plan, state), dep)| plan == &dep.plan && state == &dep.state)
            || !closure.receipts_match(self.universe)
            || !current()
        {
            return None;
        }
        closure
            .resume(self.universe, &self.limits, cancel, current)
            .map(|result| result.map_err(PlanExecutionError::from))
    }
}
