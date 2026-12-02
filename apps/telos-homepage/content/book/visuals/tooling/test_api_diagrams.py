"""Use existing documentation fixtures only as tests; never publish them."""
import json
import unittest
import generate_api_diagrams
import render

class ApiProjectionTests(unittest.TestCase):
    def test_exact_identity_projection(self):
        path=render.REPO/"apps/telos-docs/fixtures/comprehensive/api-docs.json"
        raw=json.loads(path.read_text())
        symbol=raw["symbols"][0]
        models=generate_api_diagrams.project(path,[symbol["identityKey"]])
        actual={n["member_id"] for m in models for n in m["navigation"] if "member_id" in n}
        self.assertEqual(actual,{m["id"] for m in symbol["members"]})
        for model in models:
            render.validate(model)
            self.assertEqual(model["navigation"][0]["identity_key"],symbol["identityKey"])
            self.assertIn("<svg",render.render(model))

    def test_unknown_identity_fails(self):
        path=render.REPO/"apps/telos-docs/fixtures/small/api-docs.json"
        with self.assertRaises(render.Invalid):
            generate_api_diagrams.project(path,["missing"])

    def test_unknown_atlas_target_fails(self):
        path=render.DEV/"visuals/gallery/class-tower.diagram.json"
        model=json.loads(path.read_text())
        model["navigation"][0]["target"]="missing"
        with self.assertRaises(render.Invalid):render.validate(model)
