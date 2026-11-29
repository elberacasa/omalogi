//! A mouse that keeps its settings on the computer, such as the MX Master line: it has no
//! onboard profiles. `omalogi info` and `omalogi dpi` work with it; nothing else opens it.

mod support;

use omalogi::{
    device::{CLI_SOFTWARE_ID, Session},
    hidraw::unlisted,
};
use support::FakeG502x;

async fn session(device: FakeG502x) -> Session {
    Session::connect(
        device,
        unlisted(0xB042, "MX Master 4"),
        "emulated".to_owned(),
        CLI_SOFTWARE_ID,
    )
    .await
    .expect("session starts")
}

fn mx_master() -> FakeG502x {
    FakeG502x::new()
        .with_product_id(0xB042)
        .with_device_name("MX Master 4")
        .without_onboard_profiles()
}

#[tokio::test]
async fn a_mouse_without_onboard_profiles_shows_its_info_and_takes_a_dpi() {
    let device = mx_master();
    let state = device.state();
    let mut session = session(device).await;
    assert!(session.is_host_mouse().await);
    assert!(session.is_host());
    assert!(
        !session.is_editable_mouse().await,
        "nothing of profile editing opens it"
    );

    let info = session.host_info().await.expect("info");
    assert_eq!(info.name, "MX Master 4", "the name it reports");
    assert_eq!(info.product_id, 0xB042);
    assert!(!info.onboard_profiles);
    assert!(info.dpi_values.contains(&info.dpi));
    assert_eq!(info.battery, None, "this one reports no battery");

    let values = session.sensor_dpi_values().await.expect("DPI values");
    let other = *values
        .iter()
        .find(|&&dpi| dpi != info.dpi)
        .expect("another DPI");
    assert_eq!(session.set_live_dpi(other).await.expect("set"), other);
    assert_eq!(session.live_dpi().await.expect("live"), other);
    let state = state.lock().expect("state");
    assert_eq!(state.live_dpi, Some(other));
    assert!(state.committed.is_empty(), "no memory is written");
}

#[tokio::test]
async fn a_mouse_with_onboard_profiles_is_not_one() {
    let mut session = session(FakeG502x::new()).await;
    assert!(!session.is_host_mouse().await);
    assert!(!session.is_host());
}

#[tokio::test]
async fn a_keyboard_without_onboard_profiles_is_left_alone() {
    const KEYBOARD: u8 = 0;
    let mut session = session(mx_master().with_device_type(KEYBOARD)).await;
    assert!(!session.is_host_mouse().await);
    assert!(!session.is_host());
}
