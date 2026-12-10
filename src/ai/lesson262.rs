#[derive(Debug, PartialEq)]
pub enum ActionState {
    Proposed,
    Approved,
    Rejected,
}
pub fn decide(approved: bool) -> ActionState {
    if approved {
        ActionState::Approved
    } else {
        ActionState::Rejected
    }
}
#[test]
fn rejected_action_stays_rejected() {
    assert_eq!(decide(false), ActionState::Rejected);
}
