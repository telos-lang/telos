# Evidence scripts

Run from this plan directory: python3 scripts/census.py . (or pass plan path). Generates spec/API and source inventory aids in evidence/. Re-run after changes; preserve baseline separately in evidence/baseline.txt. No build, no mutation outside plan. Census extracts code blocks, declaration name candidates and rule occurrences heuristically; review prose and exports manually. A name match is not conformance, duplicate rule references are not duplicate owners. Do not substitute the census for semantic verification.
