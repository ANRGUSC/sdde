use stateright::{temporal::{Fairness, Formula, Graph, Limits, Mode, Verdict}, Model};

const DEPOSIT: u8 = 5;
const PRICE: u8 = 2;
const DEADLINE: u8 = 2;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
struct State {
    time: u8, buyer: bool, seller: bool, outcome: u8, escrow: u8,
    buyer_paid: u8, seller_paid: u8,
}
impl State {
    fn pending(&self) -> bool { self.buyer && self.seller && self.outcome == 0 }
    fn expired_funded(&self) -> bool {
        self.time == DEADLINE && self.outcome == 0 && (self.buyer || self.seller)
    }
    fn safe(&self) -> bool {
        self.escrow + self.buyer_paid + self.seller_paid ==
            DEPOSIT * (u8::from(self.buyer) + u8::from(self.seller)) &&
        match self.outcome {
            0 => self.buyer_paid == 0 && self.seller_paid == 0,
            1 => self.buyer && self.seller && self.escrow == 0 &&
                 self.buyer_paid == DEPOSIT - PRICE && self.seller_paid == DEPOSIT + PRICE,
            2 => self.escrow == 0 && self.buyer_paid == DEPOSIT * u8::from(self.buyer) &&
                 self.seller_paid == DEPOSIT * u8::from(self.seller),
            _ => false,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action { Idle, Tick, BuyerFunds, SellerFunds, BuyerApproves, Refund }

struct Escrow { deadline_variant: bool }
impl Model for Escrow {
    type State = State;
    type Action = Action;
    fn init_states(&self) -> Vec<State> { vec![State::default()] }
    fn actions(&self, s: &State, out: &mut Vec<Action>) {
        out.push(Action::Idle);
        if s.time < DEADLINE { out.push(Action::Tick); }
        if s.outcome != 0 { return; }
        if !self.deadline_variant || s.time < DEADLINE {
            if !s.buyer { out.push(Action::BuyerFunds); }
            if !s.seller { out.push(Action::SellerFunds); }
            if s.pending() { out.push(Action::BuyerApproves); }
        }
        if self.deadline_variant && s.expired_funded() { out.push(Action::Refund); }
    }
    fn next_state(&self, s: &State, a: Action) -> Option<State> {
        let mut n = *s;
        match a {
            Action::Idle => {}
            Action::Tick => n.time += 1,
            Action::BuyerFunds => { n.buyer = true; n.escrow += DEPOSIT; }
            Action::SellerFunds => { n.seller = true; n.escrow += DEPOSIT; }
            Action::BuyerApproves => {
                n.outcome = 1; n.escrow = 0;
                n.buyer_paid = DEPOSIT - PRICE; n.seller_paid = DEPOSIT + PRICE;
            }
            Action::Refund => {
                n.outcome = 2; n.escrow = 0;
                n.buyer_paid = u8::from(n.buyer) * DEPOSIT;
                n.seller_paid = u8::from(n.seller) * DEPOSIT;
            }
        }
        Some(n)
    }
}
fn check(graph: &Graph<Escrow>, name: &str, formula: Formula<State, Action>,
         assumptions: &[Fairness<State, Action>], expected: bool) {
    match graph.check(&formula, assumptions) {
        Verdict::Verified if expected => println!("{name}: verified in this finite model"),
        Verdict::Violated(trace) if !expected => {
            assert!(graph.replay(&trace));
            assert!(graph.fair(&trace, assumptions));
            assert_eq!(graph.holds(&trace, &formula), Some(false));
            println!("{name}: false; replayed counterexample (prefix {}, cycle {})",
                     trace.prefix.len(), trace.cycle.len());
        }
        verdict => panic!("{name}: unexpected {verdict:?}"),
    }
}

fn main() {
    for deadline_variant in [false, true] {
        let model = Escrow { deadline_variant };
        let graph = Graph::explore(&model, Mode::Terminal, Limits::default()).unwrap();
        let n = graph.states().len();
        let e: usize = (0..n).map(|i| graph.edges(i).iter().filter(|e| e.action.is_some()).count()).sum();
        println!("deadline_variant={deadline_variant}: {n} states, {e} explicit edges");
        assert_eq!((n, e), if deadline_variant { (18, 41) } else { (15, 40) });
        assert!(graph.states().iter().any(State::pending));
        assert!(graph.states().iter().any(|s| s.outcome == 1));
        check(&graph, "accounting and outcome-specific payout",
              Formula::state("safe", State::safe).always(), &[], true);
        check(&graph, "terminal outcome remains fixed",
              Formula::step("terminal irreversible", |s: &State, _, t| s.outcome == 0 || s.outcome == t.outcome).always(), &[], true);
        check(&graph, "new settlement requires both deposits and buyer approval",
              Formula::step("settlement guard", |s: &State, a, t|
                  s.outcome == 1 || t.outcome != 1 ||
                  (s.pending() && a == Some(&Action::BuyerApproves))).always(), &[], true);
        if deadline_variant {
            assert_eq!(graph.states().iter().filter(|s| s.expired_funded()).count(), 3);
            assert!(graph.states().iter().any(|s| s.outcome == 2));
            let recovery = || Formula::state("funded and expired", State::expired_funded)
                .leads_to(Formula::state("refunded", |s: &State| s.outcome == 2));
            check(&graph, "funded and expired eventually refunds, no fairness", recovery(), &[], false);
            let fair = [Fairness::weak("refund invocation", |_: &State, a: &Action, _: &State| *a == Action::Refund)];
            check(&graph, "funded and expired eventually refunds, weak refund fairness", recovery(), &fair, true);
        } else {
            let settle = || Formula::state("funded", State::pending)
                .leads_to(Formula::state("settled", |s: &State| s.outcome == 1));
            check(&graph, "funded eventually settles, no fairness", settle(), &[], false);
            let fair = [Fairness::weak("buyer approval", |_: &State, a: &Action, _: &State| *a == Action::BuyerApproves)];
            check(&graph, "funded eventually settles, weak approval fairness", settle(), &fair, true);
        }
    }
}
