use super::*;

const RIGHT_CLICK: ButtonAction = ButtonAction::Mouse(MouseAction::Right);

fn request(button: Button, action: ButtonAction) -> ButtonRequest {
    ButtonRequest {
        button,
        change: ButtonChange::Action(action),
    }
}

#[test]
fn only_the_last_left_click_counts() {
    let one = [(Button::Left, LEFT_CLICK), (Button::Right, RIGHT_CLICK)];
    let two = [(Button::Left, LEFT_CLICK), (Button::Right, LEFT_CLICK)];

    assert!(request(Button::Left, RIGHT_CLICK).loses_primary_click(&one));
    assert!(!request(Button::Left, LEFT_CLICK).loses_primary_click(&one));
    assert!(!request(Button::Right, LEFT_CLICK).loses_primary_click(&one));
    assert!(!request(Button::Left, RIGHT_CLICK).loses_primary_click(&two));
}
