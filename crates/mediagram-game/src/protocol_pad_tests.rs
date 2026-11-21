use crate::protocol::{ClientMsg, ServerMsg};
use crate::protocol_pad::PadThrow;

fn roundtrip<T>(value: &T, json: &str)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    assert_eq!(serde_json::to_string(value).unwrap(), json);
    assert_eq!(&serde_json::from_str::<T>(json).unwrap(), value);
}

#[test]
fn pad_without_a_throw_decodes() {
    let json = r#"{"t":"pad","seq":3,"at":1200.5,"x":0.5,"y":-1.0,"buttons":1}"#;
    let msg: ClientMsg = serde_json::from_str(json).unwrap();
    assert!(matches!(msg, ClientMsg::Pad { seq: 3, throw: None, .. }));
}

#[test]
fn pad_with_a_throw_decodes() {
    let json = r#"{"t":"pad","seq":3,"at":1200.5,"x":0.5,"y":-1.0,"buttons":1,"throw":{"strength":0.8,"angle":-0.25}}"#;
    let ClientMsg::Pad { throw, .. } = serde_json::from_str(json).unwrap() else { panic!("not a pad") };
    assert_eq!(throw, Some(PadThrow { strength: 0.8, angle: -0.25 }));
}

#[test]
fn server_pad_round_trips() {
    let msg = ServerMsg::Pad { player: 2, seq: 9, at: 10.0, x: 0.0, y: 0.0, buttons: 0, throw: None };
    roundtrip(&msg, r#"{"t":"pad","player":2,"seq":9,"at":10.0,"x":0.0,"y":0.0,"buttons":0,"throw":null}"#);
}
