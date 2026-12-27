use super::*;

#[test]
fn every_item_id_leads_back_to_its_target() {
    let targets = [
        MenuTarget::Stage(3),
        MenuTarget::Rate(PollingRate::Hz8000),
        MenuTarget::Profile(255),
    ];

    for target in targets {
        assert_eq!(event_of(&target_id(target)), Some(TrayEvent::Pick(target)));
    }
}

#[test]
fn unknown_ids_ask_for_nothing() {
    for id in ["", "stage", "stage:x", "rate:300", "profile:256", "other:1"] {
        assert_eq!(event_of(id), None, "{id}");
    }
}
