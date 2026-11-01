//! `telos dev`, the development interpreter, driven as a subprocess: exit
//! statuses, diagnostics and tracebacks, fiber traces, and golden programs.

mod diagnostic_cli;
mod exit_codes;
mod fiber_trace;
mod golden;
mod numeric_diagnostics;
mod send_arity;
mod smoke;
mod traceback;
mod universe;
