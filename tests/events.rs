use gilrs::Button;
use osynic_pad::button_to_string;

#[test]
fn known_buttons_map_to_config_names() {
    let cases = [
        (Button::South, "South"),
        (Button::East, "East"),
        (Button::North, "North"),
        (Button::West, "West"),
        (Button::C, "C"),
        (Button::Z, "Z"),
        (Button::LeftTrigger, "LeftTrigger"),
        (Button::LeftTrigger2, "LeftTrigger2"),
        (Button::RightTrigger, "RightTrigger"),
        (Button::RightTrigger2, "RightTrigger2"),
        (Button::Select, "Select"),
        (Button::Start, "Start"),
        (Button::Mode, "Mode"),
        (Button::LeftThumb, "LeftThumb"),
        (Button::RightThumb, "RightThumb"),
        (Button::DPadUp, "DPadUp"),
        (Button::DPadDown, "DPadDown"),
        (Button::DPadLeft, "DPadLeft"),
        (Button::DPadRight, "DPadRight"),
    ];

    for (button, expected) in cases {
        assert_eq!(button_to_string(button), expected, "{button:?}");
    }
}

#[test]
fn unknown_button_maps_to_unknown() {
    assert_eq!(button_to_string(Button::Unknown), "Unknown");
}
