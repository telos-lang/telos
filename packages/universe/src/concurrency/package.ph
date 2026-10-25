//! Cooperative concurrency and fiber runtime primitives.
//!
//! Exposes concurrency and asynchronous execution building blocks:
//! - [`universe.concurrency.fiber`] — Fibers, asynchronous [`Future`], cooperative scheduler, and [`System`]
//! - [`universe.concurrency.completion_source.CompletionSource`] — Manual settlement handles for futures
//! - [`universe.concurrency.backoff.Backoff`] — Retry backoff calculations and suspension strategies

expose .fiber
expose .backoff
expose .completion_source
