use super::CONTROLLER_APK;
use crate::server::tests::{factory, get};
use crate::{Host, HostConfig};

#[tokio::test]
async fn the_controller_app_beside_the_log_is_served_as_a_download_once_it_is_there() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = HostConfig { preferred_port: 0, log: Some(dir.path().join("grand-allee-log.jsonl")), ..HostConfig::default() };
    let host = Host::start(cfg, factory()).await.unwrap();
    let (head, _) = get(host.port(), "/spieltisch.apk").await;
    assert!(head.starts_with("HTTP/1.1 404"), "no app yet: {head}");
    std::fs::write(dir.path().join(CONTROLLER_APK), "PK").unwrap();
    let (head, body) = get(host.port(), "/spieltisch.apk").await;
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    let head = head.to_lowercase();
    assert!(head.contains("content-type: application/vnd.android.package-archive"), "{head}");
    assert!(head.contains("filename=\"spieltisch.apk\""), "{head}");
    assert_eq!(body, "PK");
    host.stop().await;
}
