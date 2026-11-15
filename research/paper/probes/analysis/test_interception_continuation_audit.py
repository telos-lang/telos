"""Authored mutation controls for nested Proceed continuation identity audit.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .interception_continuation_audit import (
    audit_continuation_identity,
)


FRAME = """
pub struct FrameToken {
    pub frame_index: usize,
    pub generation: u64,
}
"""

VM = """
pub(crate) next_frame_generation: u64

pub(crate) fn current_frame_token(&self) -> Option<FrameToken> {
    self.frames.last().map(|frame| frame.token(self.frames.len() - 1))
}
"""

CURRENT_INTERCEPTION = """
fn drive_interception_arm(&mut self) {
    let frames = self.frames.len();
    let result = self.run_until(frames);
}
fn resume_interception(&mut self) {
    self.drive_interception_arm();
}
"""

READY_INTERCEPTION = """
struct ProceedTraceToken {
    handler_frame: FrameToken,
    proceed_ordinal: u64,
}
fn resume_interception(&mut self) {
    let handler_frame = self.current_frame_token().unwrap();
    let proceed_ordinal = self.next_proceed_sequence();
    let proceed_trace_token = ProceedTraceToken {
        handler_frame,
        proceed_ordinal,
    };
    self.active_interception_proceeds.push(proceed_trace_token);
    self.drive_interception_arm();
    self.active_interception_proceeds.pop();
}
fn capture_intercepted_call(&mut self) {
    let parent_proceed_token =
        self.active_interception_proceeds.last().copied();
}
"""


class InterceptionContinuationAuditTests(unittest.TestCase):
    def audit(self, interception=CURRENT_INTERCEPTION):
        return audit_continuation_identity(
            frame_source=FRAME,
            vm_source=VM,
            interception_source=interception,
        )

    def test_current_shape_has_window_but_no_edge_identity(self):
        result = self.audit()
        self.assertFalse(result.ready)
        self.assertIn(
            "CONT_INTERCEPTION_USES_FRAME_DEPTH_WINDOW",
            result.observations,
        )
        self.assertIn(
            "CONT_NO_PER_PROCEED_IDENTITY",
            result.reasons,
        )
        self.assertIn(
            "CONT_NO_PARENT_TOKEN_PROPAGATION_TO_NESTED_CAPTURE",
            result.reasons,
        )
        self.assertIn(
            "CONT_NO_MULTI_PROCEED_DISAMBIGUATOR",
            result.reasons,
        )

    def test_frame_token_alone_is_not_enough_for_two_proceeds(self):
        interception = """
fn resume_interception(&mut self) {
    let parent_proceed_token = self.current_frame_token().unwrap();
    self.active_interception_proceeds.push(parent_proceed_token);
    self.drive_interception_arm();
    self.active_interception_proceeds.pop();
}
"""
        result = self.audit(interception)
        self.assertFalse(result.ready)
        self.assertIn(
            "CONT_NO_MULTI_PROCEED_DISAMBIGUATOR",
            result.reasons,
        )

    def test_unique_token_without_child_propagation_is_insufficient(self):
        interception = """
fn resume_interception(&mut self) {
    let proceed_trace_token = (
        self.current_frame_token().unwrap(),
        self.next_proceed_sequence(),
    );
    self.drive_interception_arm();
}
"""
        result = self.audit(interception)
        self.assertFalse(result.ready)
        self.assertIn(
            "CONT_NO_PARENT_TOKEN_PROPAGATION_TO_NESTED_CAPTURE",
            result.reasons,
        )

    def test_composite_token_and_active_drive_stack_close_static_gate(self):
        result = self.audit(READY_INTERCEPTION)
        self.assertTrue(result.ready, result.reasons)


if __name__ == "__main__":
    unittest.main()
