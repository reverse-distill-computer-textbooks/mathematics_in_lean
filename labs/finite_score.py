"""Sum scores on active camera IDs, then compare two ways of merging scores."""
from collections.abc import Callable, Iterable
import unittest


def total(active: Iterable[int], score: Callable[[int], int]) -> int:
    """Each distinct active ID contributes once. Inputs model natural numbers."""
    return sum(score(camera) for camera in set(active))


def fixtures(camera: int) -> tuple[int, int]:
    return 2 * camera + 1, camera + 2


def scores(active: Iterable[int]) -> tuple[int, int, int]:
    ids = set(active)
    before = total(ids, lambda i: fixtures(i)[0])
    delta = total(ids, lambda i: fixtures(i)[1])
    merged = total(ids, lambda i: sum(fixtures(i)))
    return before, delta, merged


class FiniteScoreTest(unittest.TestCase):
    def test_example(self):
        self.assertEqual(scores([0, 2, 4]), (15, 12, 27))

    def test_empty_and_duplicates(self):
        self.assertEqual(scores([]), (0, 0, 0))
        self.assertEqual(scores([4, 2, 2, 0, 4]), scores([0, 2, 4]))

    def test_all_subsets_and_binary_tables(self):
        for mask in range(16):
            active = [i for i in range(4) if mask >> i & 1]
            for old in range(16):
                for new in range(16):
                    a = lambda i: old >> i & 1
                    b = lambda i: new >> i & 1
                    self.assertEqual(total(active, lambda i: a(i) + b(i)),
                                     total(active, a) + total(active, b))


if __name__ == "__main__":
    print(scores([0, 2, 4]))
