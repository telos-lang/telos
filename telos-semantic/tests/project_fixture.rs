//! Registered project authority for semantic integration fixtures.

use telos_modules::{ProjectUniverse, ResolvedProjectId};

thread_local! {
    static PROJECT: (tempfile::TempDir, ProjectUniverse) = {
        let root = tempfile::tempdir().expect("temporary fixture project");
        std::fs::write(root.path().join("main.telos"), "const A: Int = 1\n").expect("fixture project source");
        let mut projects = ProjectUniverse::new();
        let project = projects.load_synthetic_root("test", root.path(), "main").expect("register fixture project");
        assert_eq!(project, ResolvedProjectId::from_raw(1));
        (root, projects)
    };
}

pub(crate) fn projects() -> ProjectUniverse {
    PROJECT.with(|(_, projects)| projects.clone())
}
