# Start here

Read this alongside [Mathematics in Lean v4.34.0](https://leanprover-community.github.io/mathematics_in_lean/), not in place of it. The numbered sections follow the official order, but the worked examples use different problems. The official book is the reference for exercise statements and current API usage.

## Pick a starting point

- **Learning to prove in Lean?** Follow 1–4. Write down what data each hypothesis contains and what data each goal asks for before choosing tactics.
- **Comfortable with proofs, new to Mathlib?** Start with 6–9. Compare the assumptions that let a theorem travel from numbers to a general type.
- **Formalizing analysis?** Use 10–13 to connect algebraic maps, filters, calculus, and measure. Track whether statements are pointwise, local, or almost everywhere.

## Lab: splitting a finite score

Only active camera IDs contribute, and a duplicate ID must not add another score. Take IDs 0, 2, 4, with baseline values 1, 5, 9 and increments 2, 4, 6. Summing after the pointwise update yields 27. Summing the two columns separately yields 15 + 12. Lean proves the equality for arbitrary active sets and score maps. In the ports, try adding a duplicate ID or changing one score and see which invariants should hold.

![The baseline and increment columns sum separately to 15 and 12, or by rows to 27 in total.](../assets/score-grid.svg)

- [Lean theorem and checked examples](../labs/FiniteScore.lean)
- [Python implementation and tests](../labs/finite_score.py)
- [Rust implementation and tests](../labs/finite_score.rs)

## How to check your understanding

Before running a tactic, predict the next goal. For a quantified statement, try a concrete substitution to catch a reversed implication, then return to the general statement. For a proof about finite sums, ask whether the index set stays fixed; changing it invalidates simple distribution unless you account for changed membership.
