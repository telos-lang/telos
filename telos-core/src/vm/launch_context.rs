//! Immutable, per-VM program launch context carrying host-native argv and env.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};

/// Immutable per-VM environment policy.
///
/// Embedded VMs default to [`EnvPolicy::Empty`] so tests and hosts never leak
/// process-global environment state across VMs. Process-owning hosts (`telos run`,
/// `archon run`) capture a point-in-time [`EnvPolicy::Snapshot`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum EnvPolicy {
    /// Isolated empty environment (no variables visible to guest code).
    #[default]
    Empty,
    /// Immutable snapshot of host environment variables captured at launch.
    Snapshot(BTreeMap<OsString, OsString>),
}

impl EnvPolicy {
    /// Captures a point-in-time snapshot of the current process environment.
    pub fn snapshot_host() -> Self {
        Self::Snapshot(std::env::vars_os().collect())
    }

    /// Looks up a single environment variable by name.
    ///
    /// On Unix, lookup is exact and case-sensitive. On Windows, lookup falls
    /// back to ASCII case-insensitive comparison matching OS semantics.
    pub fn get(&self, name: &str) -> Option<&OsStr> {
        let Self::Snapshot(map) = self else {
            return None;
        };
        if let Some(value) = map.get(OsStr::new(name)) {
            return Some(value.as_os_str());
        }
        #[cfg(windows)]
        {
            for (k, v) in map {
                if k.to_str().is_some_and(|ks| ks.eq_ignore_ascii_case(name)) {
                    return Some(v.as_os_str());
                }
            }
        }
        None
    }
}

/// Per-execution program arguments and environment supplied by an embedding host
/// (for example `telos run` or `archon run`).
///
/// Arguments are stored in host-native [`OsString`] form without CLI syntax
/// interpretation or lossy UTF-8 conversion. Platform projection into guest
/// `System.args` / `System.argsBytes` / `System.env` values is performed at the
/// native primitive boundary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProgramLaunchContext {
    args: Box<[OsString]>,
    env: EnvPolicy,
}

impl ProgramLaunchContext {
    /// Creates a new launch context from an ordered sequence of host arguments
    /// with an isolated empty environment.
    pub fn new(args: impl IntoIterator<Item = OsString>) -> Self {
        Self {
            args: args.into_iter().collect::<Vec<_>>().into_boxed_slice(),
            env: EnvPolicy::Empty,
        }
    }

    /// Creates a new launch context with an explicit immutable environment policy.
    pub fn with_env(args: impl IntoIterator<Item = OsString>, env: EnvPolicy) -> Self {
        Self {
            args: args.into_iter().collect::<Vec<_>>().into_boxed_slice(),
            env,
        }
    }

    /// Creates a new launch context capturing the current host environment snapshot.
    pub fn snapshot_host_env(args: impl IntoIterator<Item = OsString>) -> Self {
        Self::with_env(args, EnvPolicy::snapshot_host())
    }

    /// Returns the immutable slice of host-native program arguments.
    pub fn args(&self) -> &[OsString] {
        &self.args
    }

    /// Returns the immutable environment policy for this VM.
    pub fn env(&self) -> &EnvPolicy {
        &self.env
    }

    /// Looks up a single environment variable in this VM's launch snapshot.
    pub fn env_var(&self, name: &str) -> Option<&OsStr> {
        self.env.get(name)
    }
}

#[cfg(test)]
mod tests {
    use super::{EnvPolicy, ProgramLaunchContext};
    use std::collections::BTreeMap;
    use std::ffi::OsString;

    #[test]
    fn default_is_empty() {
        let ctx = ProgramLaunchContext::default();
        assert!(ctx.args().is_empty());
        assert_eq!(ctx.env_var("PATH"), None);
    }

    #[test]
    fn preserves_order_duplicates_and_empty_args() {
        let input = vec![
            OsString::from("--flag"),
            OsString::from(""),
            OsString::from("val"),
            OsString::from("--flag"),
        ];
        let ctx = ProgramLaunchContext::new(input.clone());
        assert_eq!(ctx.args(), input.as_slice());
    }

    #[test]
    fn env_policies_are_isolated_per_vm() {
        let mut map_a = BTreeMap::new();
        map_a.insert(OsString::from("PORT"), OsString::from("8080"));
        let ctx_a = ProgramLaunchContext::with_env([], EnvPolicy::Snapshot(map_a));
        let ctx_b = ProgramLaunchContext::new([]);
        assert_eq!(ctx_a.env_var("PORT").and_then(|v| v.to_str()), Some("8080"));
        assert_eq!(ctx_a.env_var("MISSING"), None);
        assert_eq!(ctx_b.env_var("PORT"), None);
    }

    #[cfg(unix)]
    #[test]
    fn unix_preserves_invalid_utf8_bytes() {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let raw = vec![0x66, 0x6f, 0x80, 0xfe, 0xff];
        let arg = OsString::from_vec(raw.clone());
        let ctx = ProgramLaunchContext::new([arg]);
        assert_eq!(ctx.args().len(), 1);
        assert_eq!(ctx.args()[0].as_bytes(), raw.as_slice());
    }
}
