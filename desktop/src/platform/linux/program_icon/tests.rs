use super::*;

#[test]
fn the_bundled_image_makes_an_icon() {
    assert!(program_icon().is_ok());
}
