import Mathlib.Algebra.BigOperators.Ring.Finset

open scoped BigOperators

namespace Companion

/-- Sum scores for active identifiers. The finset counts each identifier only once. -/
def total {ι : Type*} (active : Finset ι) (score : ι → ℕ) : ℕ :=
  ∑ i ∈ active, score i

theorem total_merge {ι : Type*} (active : Finset ι) (before delta : ι → ℕ) :
    total active (fun i => before i + delta i) =
      total active before + total active delta := by
  unfold total
  exact Finset.sum_add_distrib

theorem total_no_active {ι : Type*} (score : ι → ℕ) :
    total ∅ score = 0 := by simp [total]

def cameras : Finset ℕ := {0, 2, 4}
def before (id : ℕ) : ℕ := 2 * id + 1
def delta (id : ℕ) : ℕ := id + 2

example : total cameras before = 15 := by decide
example : total cameras delta = 12 := by decide
example : total cameras (fun i => before i + delta i) = 27 := by decide

#eval (total cameras before, total cameras delta, total cameras (fun i => before i + delta i))
#print axioms total_merge

end Companion
