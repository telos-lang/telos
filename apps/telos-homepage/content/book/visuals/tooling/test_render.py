"""Structural and negative checks for the static semantic renderer."""
import copy
import json
import unittest
from xml.etree import ElementTree as ET
import render

class RenderTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.paths = sorted(render.DEV.rglob("*.diagram.json"))
        cls.models = {m["kind"]: m for m in (json.loads(p.read_text()) for p in cls.paths)}

    def bad(self, kind, change):
        m=copy.deepcopy(self.models[kind])
        change(m)
        with self.assertRaises(render.Invalid):
            render.validate(m)

    def test_models_and_svg(self):
        ids=set()
        self.assertEqual(set(self.models),render.KINDS)
        for p in self.paths:
            m=json.loads(p.read_text())
            self.assertNotIn(m["id"],ids)
            ids.add(m["id"])
            svg=render.render(m)
            self.assertEqual(svg,render.render(m))
            self.assertEqual(svg,p.with_suffix(".svg").read_text())
            root=ET.fromstring(svg)
            self.assertEqual(root.attrib["role"],"img")
            self.assertIsNotNone(root.find("{http://www.w3.org/2000/svg}title"))
            self.assertIsNotNone(root.find("{http://www.w3.org/2000/svg}desc"))
            self.assertNotIn("<script",svg)

    def test_missing_source(self):
        self.bad("hierarchy",lambda m:m.update(sources=["not-a-real-doc.md"]))

    def test_source_escape(self):
        self.bad("hierarchy",lambda m:m.update(sources=["../outside"]))

    def test_unknown_field(self):
        self.bad("anatomy",lambda m:m.update(pixels=[0,0]))

    def test_duplicate_node(self):
        self.bad("hierarchy",lambda m:m["body"]["root"]["children"][0].update(id=m["body"]["root"]["id"]))

    def test_port_mismatch(self):
        self.bad("pipeline",lambda m:m["body"]["stages"][1].update(input="Money"))

    def test_matrix_shape(self):
        self.bad("matrix",lambda m:m["body"]["rows"][0]["cells"].pop())

    def test_bad_provenance(self):
        self.bad("composition",lambda m:m["body"]["result"]["members"][0].update({"from":"missing"}))

    def test_unknown_edge(self):
        self.bad("relation-graph",lambda m:m["body"]["relations"][0].update(to="missing"))

    def test_relation_vocabulary(self):
        self.bad("relation-graph",lambda m:m["body"]["relations"][0].update(kind="magic"))

    def test_parallel_edge(self):
        self.bad("parallel-hierarchy",lambda m:m["body"].update(vertical_relation="class-of"))

    def test_sequence_endpoint(self):
        self.bad("sequence",lambda m:m["body"]["messages"][0].update(to="missing"))

    def test_sequence_message_kind(self):
        self.bad("sequence",lambda m:m["body"]["messages"][0].update(kind="magic"))

    def test_portable_state_topology(self):
        for path in self.paths:
            model=json.loads(path.read_text())
            if model["kind"]!="state-machine":continue
            root=ET.fromstring(render.render(model));ns="{http://www.w3.org/2000/svg}"
            self.assertEqual(len(root.findall(ns+"circle")),1)
            self.assertEqual(len([p for p in root.findall(ns+"path") if "marker-end" in p.attrib]),len(model["body"]["transitions"])+1)
            text=" ".join(t.text or "" for t in root.findall(ns+"text"))
            self.assertIn("Transition inventory",text)
            for transition in model["body"]["transitions"]:
                for key in ("guard","effect"):
                    if key in transition:self.assertIn(key.capitalize()+":",text)

    def test_state_initial(self):
        self.bad("state-machine",lambda m:m["body"].update(initial="missing"))

    def test_terminal_transition(self):
        self.bad("state-machine",lambda m:m["body"]["states"][0].update(terminal=True))

    def test_lattice_direction(self):
        def reverse(m):
            e=m["body"]["relations"][0]
            e["from"],e["to"]=e["to"],e["from"]
        self.bad("type-lattice",reverse)

    def test_lattice_kind(self):
        self.bad("type-lattice",lambda m:m["body"]["relations"][0].update(kind="superclass"))

    def test_lane_kind(self):
        self.bad("structural-lanes",lambda m:m["body"]["lanes"][0].update(kind="untyped"))

    def test_coordinate_endpoint(self):
        self.bad("coordinate-map",lambda m:m["body"]["mappings"][0].update(to="missing"))

    def test_duplicate_declaration_id(self):
        self.bad("declaration-map",lambda m:m["body"]["declarations"][0]["sections"][0]["members"][0].update(id=m["body"]["declarations"][0]["id"]))

    def test_candidate_coverage(self):
        self.bad("dispatch-resolution",lambda m:m["body"]["cases"][0]["candidates"].pop())

    def test_invalid_grant(self):
        self.bad("authority-boundary",lambda m:m["body"]["grants"][0].update(status="magic"))

    def test_derivation_empty(self):
        self.bad("derivation",lambda m:m["body"].update(premises=[]))

    def test_phase_transfer_direction(self):
        def reverse(m):
            e=m["body"]["transfers"][0]
            e["from"],e["to"]=e["to"],e["from"]
        self.bad("evaluation-phases",reverse)

    def test_storage_cycle(self):
        def cycle(m):
            e=m["body"]["references"][0]
            m["body"]["references"].append(dict({"from":e["to"],"to":e["from"],"label":"cycle"}))
        self.bad("storage-graph",cycle)

    def test_stale_source_span(self):
        m=next(json.loads(p.read_text()) for p in self.paths if json.loads(p.read_text()).get("source_links"))
        m["source_links"][0]["text"]="not the source line"
        with self.assertRaises(render.Invalid):render.validate(m)

    def test_invalid_activation_range(self):
        def invalid(m):
            m["body"]["activations"]=[dict(participant=m["body"]["participants"][0]["id"],start=0,end=999)]
        self.bad("sequence",invalid)

    def test_text_escaped(self):
        m=copy.deepcopy(self.models["anatomy"])
        m["title"]="<script>alert & x</script>"
        svg=render.render(m)
        self.assertIn("&lt;script&gt;",svg)
        self.assertNotIn("<script>",svg)
        ET.fromstring(svg)

if __name__=="__main__":
    unittest.main()
