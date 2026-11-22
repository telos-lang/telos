//! Typed-dispatch semantic certification tests.
//!
//! The production kernel has direct unit tests in `src/route_kernel.rs`.
//! This package adds the independent-oracle differential layer required by
//! `ARCH-VERIFY-NO-IMPLEMENTATION-ORACLE`.

mod differential;
mod oracle;
