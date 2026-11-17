import random
import unittest
from itertools import combinations, combinations_with_replacement, product

from . import regions as rg
from .regions import Arm, Universe, atom, compl, inter, union

TAGS = ("dog", "cat", "robot")


def singleton_universe() -> Universe:
    return Universe(TAGS, {tag: frozenset({tag}) for tag in TAGS})


def region_for(subset, flavour=0):
    """A region AST denoting ``subset``; ``flavour`` varies the syntax."""

    subset = frozenset(subset)
    positive = rg.BOT
    for tag in sorted(subset):
        positive = union(positive, atom(tag))
    if flavour == 0:
        return positive
    negative = rg.BOT
    for tag in sorted(set(TAGS) - subset):
        negative = union(negative, atom(tag))
    if flavour == 1:
        return compl(negative)
    return inter(rg.TOP, compl(inter(negative, rg.TOP)))


SUBSETS = [frozenset(c) for n in range(len(TAGS) + 1) for c in combinations(TAGS, n)]
NONEMPTY = [s for s in SUBSETS if s]


def random_region(rng, depth):
    if depth == 0 or rng.random() < 0.2:
        return rng.choice([rg.TOP, rg.BOT] + [atom(tag) for tag in TAGS])
    kind = rng.choice(["union", "inter", "compl"])
    if kind == "compl":
        return compl(random_region(rng, depth - 1))
    return (kind, random_region(rng, depth - 1), random_region(rng, depth - 1))


class RegionAlgebraTests(unittest.TestCase):
    def test_denotation_is_set_algebra_and_subtyping_is_empty_difference(self):
        universe = singleton_universe()
        rng = random.Random(20261117)
        everything = frozenset(TAGS)
        for _ in range(3000):
            left, right = random_region(rng, 4), random_region(rng, 4)
            dl, dr = universe.den(left), universe.den(right)
            self.assertEqual(universe.den(union(left, right)), dl | dr)
            self.assertEqual(universe.den(inter(left, right)), dl & dr)
            self.assertEqual(universe.den(compl(left)), everything - dl)
            self.assertEqual(universe.sub(left, right), dl <= dr)
            self.assertEqual(
                universe.sub(left, right), universe.empty(inter(left, compl(right)))
            )
            self.assertEqual(
                universe.den(compl(union(left, right))),
                universe.den(inter(compl(left), compl(right))),
            )

    def test_syntax_flavours_denote_the_same_set(self):
        universe = singleton_universe()
        for subset in SUBSETS:
            for flavour in range(3):
                self.assertEqual(universe.den(region_for(subset, flavour)), subset)


class CoqWitnessTests(unittest.TestCase):
    """Same closed examples as RegionRouteCore.RegionWitness."""

    def setUp(self):
        self.universe = Universe(
            TAGS,
            {
                "Animal": frozenset({"dog", "cat"}),
                "Pet": frozenset({"dog", "robot"}),
                "Dog": frozenset({"dog"}),
            },
        )
        animal, pet, dog = atom("Animal"), atom("Pet"), atom("Dog")
        self.animal, self.pet, self.dog = animal, pet, dog
        self.on_animal = Arm(0, (animal,), animal)
        self.on_pet = Arm(1, (pet,), pet)
        self.on_both = Arm(2, (inter(animal, pet),), dog)
        self.on_both_wide = Arm(2, (inter(animal, pet),), rg.TOP)

    def test_meet_is_neither_operand(self):
        u, both = self.universe, inter(self.animal, self.pet)
        self.assertFalse(u.sub(self.animal, both))
        self.assertFalse(u.sub(self.pet, both))
        self.assertTrue(u.sub(both, self.dog) and u.sub(self.dog, both))

    def test_admission_and_selection(self):
        u = self.universe
        full = (self.on_animal, self.on_pet, self.on_both)
        self.assertFalse(rg.admitted(u, (self.on_animal, self.on_pet)))
        self.assertTrue(rg.admitted(u, full))
        self.assertFalse(rg.admitted(u, (self.on_animal, self.on_pet, self.on_both_wide)))
        self.assertEqual(rg.select(u, full, ("dog",)), self.on_both)
        self.assertEqual(rg.select(u, full, ("cat",)), self.on_animal)
        self.assertEqual(rg.select(u, full, ("robot",)), self.on_pet)
        both = union(self.animal, self.pet)
        self.assertTrue(rg.call_check(u, full, (both,), both))
        self.assertFalse(rg.call_check(u, (self.on_animal,), (rg.TOP,), rg.TOP))


def one_slot_arms(result_choices):
    arms = []
    for index, (domain, result) in enumerate(product(NONEMPTY, result_choices)):
        arms.append(Arm(index, (region_for(domain, index % 3),), region_for(result, (index + 1) % 3)))
    return arms


class ExhaustiveCoherenceTests(unittest.TestCase):
    def check_route_set(self, universe, arms, stats):
        accepted = rg.admitted(universe, arms)
        verdict = rg.oracle_coherent(universe, arms)
        if accepted:
            stats["admitted"] += 1
            self.assertTrue(verdict.coherent, (arms, verdict))
            for tags in product(TAGS, repeat=len(arms[0].domain)):
                chosen = rg.select(universe, arms, tags)
                expected = rg.oracle_select(universe, arms, tags)
                self.assertEqual(None if chosen is None else chosen.arm_id, expected)
                for other in arms:
                    if chosen is not None and rg.admits(universe, other, tags):
                        self.assertTrue(universe.sub(chosen.result, other.result))
        else:
            stats["rejected"] += 1
            if verdict.coherent:
                stats["conservative"] += 1

    def test_every_admitted_one_slot_route_set_is_oracle_coherent(self):
        universe = singleton_universe()
        results = [frozenset({"dog"}), frozenset({"dog", "cat"}), frozenset(TAGS), frozenset()]
        arms = one_slot_arms(results)
        stats = {"admitted": 0, "rejected": 0, "conservative": 0}
        for size in (1, 2, 3):
            for route_set in combinations(arms, size):
                self.check_route_set(universe, route_set, stats)
        self.assertGreater(stats["admitted"], 100)
        self.assertGreater(stats["rejected"], 100)

    def test_sampled_two_slot_route_sets(self):
        universe = singleton_universe()
        rng = random.Random(7)
        stats = {"admitted": 0, "rejected": 0, "conservative": 0}
        for _ in range(4000):
            arms = tuple(
                Arm(
                    index,
                    (
                        region_for(rng.choice(NONEMPTY), rng.randrange(3)),
                        region_for(rng.choice(NONEMPTY), rng.randrange(3)),
                    ),
                    region_for(rng.choice(SUBSETS), rng.randrange(3)),
                )
                for index in range(rng.randrange(1, 5))
            )
            self.check_route_set(universe, arms, stats)
        self.assertGreater(stats["admitted"], 50)
        self.assertGreater(stats["rejected"], 50)

    def test_additive_publication_keeps_checked_calls(self):
        universe = singleton_universe()
        rng = random.Random(11)
        kept = 0
        for _ in range(40000):
            pool = [
                Arm(i, (region_for(rng.choice(NONEMPTY)),), region_for(rng.choice(SUBSETS)))
                for i in range(4)
            ]
            old, new = tuple(pool[:2]), tuple(pool)
            call, result = (region_for(rng.choice(NONEMPTY)),), region_for(rng.choice(SUBSETS))
            if not (rg.admitted(universe, old) and rg.call_check(universe, old, call, result)):
                continue
            if rg.admitted(universe, new):
                kept += 1
                self.assertTrue(rg.call_check(universe, new, call, result))
        self.assertGreater(kept, 20)


class MutationControlTests(unittest.TestCase):
    """Dropping any admission rule admits an oracle-incoherent route set."""

    def find_escape(self, skipped, reason):
        universe = singleton_universe()
        results = [frozenset({"dog"}), frozenset(TAGS)]
        base = one_slot_arms(results)
        # Reused identities let the DISTINCT mutant be observable.
        clones = [Arm(arm.arm_id + 1000, arm.domain, arm.result) for arm in base]
        for route_set in combinations_with_replacement(base + clones, 2):
            if rg.admitted(universe, route_set, skip=(skipped,)):
                verdict = rg.oracle_coherent(universe, route_set)
                if not verdict.coherent and verdict.reason == reason:
                    self.assertFalse(rg.admitted(universe, route_set))
                    return route_set
        return None

    def test_meet_rule_is_necessary(self):
        self.assertIsNotNone(self.find_escape("meet", "ambiguous"))

    def test_distinct_rule_is_necessary(self):
        self.assertIsNotNone(self.find_escape("distinct", "duplicate"))

    def test_monotone_rule_is_necessary(self):
        self.assertIsNotNone(self.find_escape("monotone", "widening"))

    def test_explicit_meet_rule_is_conservative(self):
        # The overlap {dog, cat} of two unordered arms is covered piecewise by
        # two narrower arms. Every tuple has a unique least arm, yet no single
        # arm equals the overlap, so the explicit-meet rule rejects. Admission
        # is sound, not complete.
        tags = ("dog", "cat", "robot", "drone")
        universe = Universe(tags, {tag: frozenset({tag}) for tag in tags})

        def r(*members):
            region = rg.BOT
            for member in members:
                region = union(region, atom(member))
            return region

        piecewise = (
            Arm(0, (r("dog", "cat", "robot"),), rg.TOP),
            Arm(1, (r("dog", "cat", "drone"),), rg.TOP),
            Arm(2, (r("dog"),), rg.TOP),
            Arm(3, (r("cat"),), rg.TOP),
        )
        self.assertTrue(rg.oracle_coherent(universe, piecewise).coherent)
        self.assertFalse(rg.admitted(universe, piecewise))
        with_meet = piecewise + (Arm(4, (r("dog", "cat"),), rg.TOP),)
        self.assertTrue(rg.admitted(universe, with_meet))
        self.assertTrue(rg.oracle_coherent(universe, with_meet).coherent)


if __name__ == "__main__":
    unittest.main()
