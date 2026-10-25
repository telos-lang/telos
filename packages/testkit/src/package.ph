@!documentation("Explicit test registration for archon test binaries.")

expose .suite
expose .harness

from .suite import Suite
from .harness import Harness

export Suite, Harness
