import Mathlib.Basic.Real.Basic
import Mathlib.Data.Nat.Factorial.DoubleFactorial
import Mathlib.Algebra.BigOperators.Group.Finset.Basic
import Mathlib.Data.Fintype.Basic
import Mathlib.Data.Finset.Card

abbrev XZPoint := Fin 3 → ℝ

noncomputable def xzMean (a b c : ℕ) : ℝ :=
  if a % 2 = 0 ∧ b % 2 = 0 ∧ c % 2 = 0 then
    (Nat.doubleFactorial (a - 1) : ℝ) * Nat.doubleFactorial (b - 1) *
      Nat.doubleFactorial (c - 1) / Nat.doubleFactorial (a + b + c + 1)
  else 0

def xzDesign (t : ℕ) (X : Finset XZPoint) : Prop :=
  (∀ x ∈ X, (∑ i : Fin 3, x i ^ 2) = 1) ∧
  ∀ a b c : ℕ, a + b + c ≤ t →
    (∑ x ∈ X, x 0 ^ a * x 1 ^ b * x 2 ^ c) =
      (X.card : ℝ) * xzMean a b c

def wishpool_target_prop : Prop :=
  ∀ t₀ : ℕ, 0 < t₀ →
    ∃ (γ : ℝ) (X : ℕ → Finset XZPoint), 0 < γ ∧
      ∀ j : ℕ,
        let t := 2 ^ j * t₀
        X j ⊂ X (j + 1) ∧
        (X j).card = (t + 1) ^ 2 ∧
        xzDesign t (X j) ∧
        ∀ x ∈ X j, ∀ y ∈ X j, x ≠ y →
          γ ^ 2 ≤ ((t : ℝ) + 1) ^ 2 * (∑ i : Fin 3, (x i - y i) ^ 2)
