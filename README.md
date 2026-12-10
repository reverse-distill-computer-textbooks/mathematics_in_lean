# Mathematics in Lean: study companion

Original study notes for the community's [Mathematics in Lean v4.34.0](https://leanprover-community.github.io/mathematics_in_lean/), credited to Jeremy Avigad, Patrick Massot, and contributors. Use the official book for exercises and its original proofs. This companion gives different examples, proof-planning advice, and revision questions. It does not reproduce the book's solutions.

## Read

Run `python3 -m http.server 8000 --bind 127.0.0.1` at the repository root and open [localhost:8000](http://127.0.0.1:8000/). The reader loads Markdown over HTTP and uses pinned browser libraries from CDNs. You can also open [Start](chapters/start.md) and the numbered files directly on GitHub. The chapter index and the section numbers follow the official HTML.

## Reproduce the lab

The [Lean proof](labs/FiniteScore.lean) checks an additive invariant about active camera scores for every finite set and every pair of natural-valued scoring functions. The [Python](labs/finite_score.py) and [Rust](labs/finite_score.rs) ports reproduce the examples and exhaustively test 4,096 small cases each. The ports illustrate the property; they do not prove it.

Use an installed [Lean/Elan toolchain](https://lean-lang.org/install/) and an upstream checkout pinned to the revision below. From the root of **this guide**:

```sh
git clone https://github.com/leanprover-community/mathematics_in_lean.git /tmp/mil-upstream
git -C /tmp/mil-upstream checkout --detach cff01285931648054c4fe6817baed0ccd45c0372
guide="$PWD"
(cd /tmp/mil-upstream &&
  lake exe cache get Mathlib.Algebra.BigOperators.Ring.Finset &&
  lake env lean "$guide/labs/FiniteScore.lean")

python3 -m unittest discover -s labs -p '*.py'
python3 labs/finite_score.py
rustc --edition=2021 --test labs/finite_score.rs -o /tmp/finite-score-test
/tmp/finite-score-test
rustc --edition=2021 labs/finite_score.rs -o /tmp/finite-score
/tmp/finite-score
```

Expected output from each demo is `(15, 12, 27)`. The theorem uses the unbounded natural numbers. The Rust fixture is bounded; a production implementation with large scores needs checked arithmetic or arbitrary precision.

## Edition baseline

- [Upstream source revision](https://github.com/leanprover-community/mathematics_in_lean/tree/cff01285931648054c4fe6817baed0ccd45c0372), including the chapter inventory and `lean-toolchain` pin: Lean v4.34.0.
- [Pinned Mathlib source](https://github.com/leanprover-community/mathlib4/tree/5ed2965256430c3649e86755f9576b54eca72435), as resolved by the upstream Lake lockfile.
- The source content, examples, and solutions above are not vendored. The companion's license covers this repository's original material, not upstream works.
