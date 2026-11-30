# Malformed fixtures

The recovery suite generates a deterministic Cartesian corpus of punctuation,
keywords, Unicode, quote/comment starts and newline boundaries. Each input must
terminate and preserve every physical byte and a single final EOF token.

The suite is not a fuzzer timeout harness: the eventual execution process needs
a hard external time limit. Add shrunk regression sources here when a failure is
reproduced. Do not classify a failed semantic bootstrap as a parser failure.
