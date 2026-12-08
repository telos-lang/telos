# E003 source analysis

Root planning enters build_virtual_shape(expr, 0, 0). For Tagged(7, Point(10,20)):

1. tag is scalar at root offset 0; running offset becomes 1.
2. Point is discovered recursively with current_leaf_offset = 1.
3. Point records x leaf_offset = 1 and y leaf_offset = 2.
4. Tagged records the nested Point at parent leaf_offset = 1 and reports three leaves.

The compiled nested constructor computes nested_head = head_slot + 1. Inside the child shape, x is written to nested_head + 1 = head_slot + 2 and y to nested_head + 2 = head_slot + 3. Only head_slot through head_slot + 2 were reserved for three leaves.

Projection composition repeats the same double addition: parent offset 1 plus child offset 1/2.

For a nested first component, the parent offset is zero, so the defect is masked. This explains why direct first-lane examples could pass.

Classification: SOURCE-CONFIRMED implementation defect in offset convention. Runtime consequence remains to be measured by the experiment.

A repair must select one coordinate convention. Subshape-relative offsets are the natural contract because recursive lowering already composes nested_head and traversal already composes parent offsets. Under that contract every recursive build starts its local offsets at zero while leaf_count remains local to the subshape. This is a proposed correction direction, not an authorized patch.
