//! Pure transition function shared by Stateright-TL and Aeneas.
#[cfg_attr(not(sdde_extract), derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash))]
pub struct State {
    pub time: u8, pub buyer: bool, pub seller: bool, pub outcome: u8,
    pub escrow: u8, pub buyer_paid: u8, pub seller_paid: u8,
}

#[cfg_attr(not(sdde_extract), derive(Clone, Copy, Debug, PartialEq, Eq))]
pub enum Action { Idle, Tick, BuyerFunds, SellerFunds, BuyerApproves, Refund }

pub fn step(deadline: bool, mut s: State, a: Action) -> Option<State> {
    let open = s.outcome == 0 && (!deadline || s.time < 2);
    match a {
        Action::Idle => {}
        Action::Tick if s.time < 2 => s.time += 1,
        Action::BuyerFunds if open && !s.buyer => {
            s.buyer = true;
            s.escrow += 5;
        }
        Action::SellerFunds if open && !s.seller => {
            s.seller = true;
            s.escrow += 5;
        }
        Action::BuyerApproves if open && s.buyer && s.seller => {
            s.outcome = 1;
            s.escrow = 0;
            s.buyer_paid = 5 - 2;
            s.seller_paid = 5 + 2;
        }
        Action::Refund if deadline && s.time == 2 && s.outcome == 0 && (s.buyer || s.seller) => {
            s.outcome = 2;
            s.escrow = 0;
            s.buyer_paid = if s.buyer { 5 } else { 0 };
            s.seller_paid = if s.seller { 5 } else { 0 };
        }
        _ => return None,
    }
    Some(s)
}
