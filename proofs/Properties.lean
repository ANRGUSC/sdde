import Extracted
open kernel Action
deriving instance DecidableEq for State
deriving instance DecidableEq for Action
set_option maxHeartbeats 8000000
set_option maxRecDepth 8000

def initial : State := ⟨0#u8,false,false,0#u8,0#u8,0#u8,0#u8⟩
def rows (t : Byte) : List State :=
  [ {initial with time := t},
    ⟨t,true,false,0#u8,5#u8,0#u8,0#u8⟩,
    ⟨t,false,true,0#u8,5#u8,0#u8,0#u8⟩,
    ⟨t,true,true,0#u8,10#u8,0#u8,0#u8⟩,
    ⟨t,true,true,1#u8,0#u8,3#u8,7#u8⟩ ]

def region (d : Bool) := rows 0#u8 ++ rows 1#u8 ++ rows 2#u8 ++
  if d then [⟨2#u8,true,false,2#u8,0#u8,5#u8,0#u8⟩,
             ⟨2#u8,false,true,2#u8,0#u8,0#u8,5#u8⟩,
             ⟨2#u8,true,true,2#u8,0#u8,5#u8,5#u8⟩] else []

def safe (s : State) : Bool :=
  let b := if s.buyer then 5 else 0
  let p := if s.seller then 5 else 0
  let x := s.buyer_paid.val
  let y := s.seller_paid.val
  let e := s.escrow.val
  e + x + y == b + p &&
    match s.outcome.val with
    | 0 => x == 0 && y == 0
    | 1 => s.buyer && s.seller && e == 0 && x == 5-2 && y == 5+2
    | 2 => e == 0 && x == b && y == p
    | _ => false

def pending (s : State) := s.buyer && s.seller && s.outcome.val == 0
def trigger (d : Bool) (s : State) :=
  if d then s.time.val == 2 && s.outcome.val == 0 && (s.buyer || s.seller)
  else pending s
def act (d : Bool) := if d then Refund else BuyerApproves
def goal (d : Bool) (s : State) := s.outcome.val = if d then 2 else 1
def enabled (d : Bool) (s : State) (a : Action) :=
  (step d s a).bind id |>.isSome
def actions := [Idle, Tick, BuyerFunds, SellerFunds, BuyerApproves, Refund]

-- Each enabled edge stays inside the candidate invariant. Check failure
-- separately from disabledness, so an overflow cannot erase an obligation.
def edge (d : Bool) (s : State) (a : Action) : Bool :=
  match step d s a with
  | none => false
  | some none => true
  | some (some t) =>
    decide (t ∈ region d) &&
    (s.outcome.val == 0 || s.outcome == t.outcome) &&
    (s.outcome.val == 1 || t.outcome.val != 1 || (pending s && a == BuyerApproves)) &&
    (!trigger d s || (if a == act d then t.outcome.val == (if d then 2 else 1)
                      else trigger d t))

theorem certificate (d : Bool) :
    initial ∈ region d ∧ ∀ s ∈ region d, safe s = true ∧
    (trigger d s = true → enabled d s (act d) = true) ∧
    ∀ a ∈ actions, edge d s a = true := by
  cases d <;> decide +kernel

structure Run (d : Bool) where
  s : Nat → State
  a : Nat → Action
  start : s 0 = initial
  valid : ∀ i, step d (s i) (a i) = some (some (s (i+1)))

variable {d : Bool} (r : Run d)
theorem transition (i : Nat) (h : r.s i ∈ region d) :
    r.s (i+1) ∈ region d ∧
    ( (r.s i).outcome.val = 0 ∨ (r.s i).outcome = (r.s (i+1)).outcome ) ∧
    ( (r.s i).outcome.val = 1 ∨ (r.s (i+1)).outcome.val ≠ 1 ∨
      pending (r.s i) = true ∧ r.a i = BuyerApproves ) ∧
    (trigger d (r.s i) = true →
      if r.a i = act d then goal d (r.s (i+1)) else trigger d (r.s (i+1)) = true) := by
  have ha : r.a i ∈ actions := by cases r.a i <;> decide
  have he := ((certificate d).2 _ h).2.2 _ ha
  simp [edge, r.valid i, Bool.and_eq_true, Bool.or_eq_true] at he
  rcases he with ⟨⟨⟨hc, ht⟩, hg⟩, hp⟩
  refine ⟨hc, ht, ?_, ?_⟩
  · exact or_assoc.mp hg
  · intro htr
    exact hp.resolve_left (by simp [htr])

theorem invariant (i : Nat) : r.s i ∈ region d := by
  induction i with
  | zero => rw [r.start]; exact (certificate d).1
  | succ i ih => exact (transition r i ih).1

theorem accounting (i : Nat) : safe (r.s i) = true :=
  ((certificate d).2 _ (invariant r i)).1

theorem terminal (i : Nat) (h : (r.s i).outcome.val ≠ 0) :
    (r.s i).outcome = (r.s (i+1)).outcome :=
  (transition r i (invariant r i)).2.1.resolve_left h

theorem settlementGuard (i : Nat) (h : (r.s i).outcome.val ≠ 1)
    (ht : (r.s (i+1)).outcome.val = 1) :
    pending (r.s i) = true ∧ r.a i = BuyerApproves :=
  ((transition r i (invariant r i)).2.2.1.resolve_left h).resolve_left (fun ne => ne ht)

-- Weak action fairness on every suffix. Time itself has no fairness premise.
def WeakFair (a : Action) : Prop :=
  ∀ i, (∀ j ≥ i, enabled d (r.s j) a = true) → ∃ j ≥ i, r.a j = a

def LeadsTo : Prop :=
  ∀ i, trigger d (r.s i) = true → ∃ j ≥ i, goal d (r.s j)

theorem progress (fair : WeakFair r (act d)) : LeadsTo r := by
  intro i hi
  apply Classical.byContradiction
  intro never
  have stays : ∀ j ≥ i, trigger d (r.s j) = true := by
    intro j hj
    induction hj with
    | refl => exact hi
    | @step j hj ih =>
      have next := (transition r j (invariant r j)).2.2.2 ih
      split at next
      · exact False.elim (never ⟨j+1, Nat.le.step hj, next⟩)
      · exact next
  obtain ⟨j, hj, fires⟩ := fair i (fun k hk =>
    ((certificate d).2 _ (invariant r k)).2.1 (stays k hk))
  have next := (transition r j (invariant r j)).2.2.2 (stays j hj)
  rw [ite_eq_left fires] at next
  exact never ⟨j+1, Nat.le.step hj, next⟩

theorem fairSettlement (p : Run false) (h : WeakFair p BuyerApproves) :
    LeadsTo p := progress p h
theorem fairRefund (p : Run true) (h : WeakFair p Refund) :
    LeadsTo p := progress p h

-- Both variants permit these four steps and then an infinite idle suffix.
def frozen : Nat → State
  | 0 => initial
  | 1 => ⟨0#u8,true,false,0#u8,5#u8,0#u8,0#u8⟩
  | 2 => ⟨0#u8,true,true,0#u8,10#u8,0#u8,0#u8⟩
  | 3 => ⟨1#u8,true,true,0#u8,10#u8,0#u8,0#u8⟩
  | _ => ⟨2#u8,true,true,0#u8,10#u8,0#u8,0#u8⟩
def schedule : Nat → Action
  | 0 => BuyerFunds
  | 1 => SellerFunds
  | 2 | 3 => Tick
  | _ => Idle

def stalled (d : Bool) : Run d where
  s := frozen
  a := schedule
  start := rfl
  valid := by
    intro i
    match i with
    | 0 | 1 | 2 | 3 | _+4 => cases d <;> rfl

theorem counterexample (mode : Bool) : ¬ LeadsTo (stalled mode) := by
  intro live
  obtain ⟨j,hj,h⟩ := live 4 (by cases mode <;> rfl)
  obtain ⟨k,rfl⟩ := Nat.exists_eq_add_of_le hj
  rw [Nat.add_comm] at h
  cases mode <;> exact absurd h (by intro e; cases e)

#print axioms accounting
#print axioms terminal
#print axioms settlementGuard
#print axioms fairSettlement
#print axioms fairRefund
#print axioms counterexample
