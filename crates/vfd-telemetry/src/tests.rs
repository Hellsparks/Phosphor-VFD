//! Tests use a small schema written here, shaped like the game's, never CIG's own files.

use prost::Message;
use prost_reflect::{DynamicMessage, Value};
use prost_types::field_descriptor_proto::{Label, Type};
use prost_types::{
    DescriptorProto, EnumDescriptorProto, EnumValueDescriptorProto, FieldDescriptorProto,
    FileDescriptorProto, MethodDescriptorProto, ServiceDescriptorProto,
};
use vfd_core::protocol::Signal;

use crate::{flatten, schema};

fn field(
    name: &str,
    n: i32,
    ty: Type,
    type_name: Option<&str>,
    label: Label,
) -> FieldDescriptorProto {
    FieldDescriptorProto {
        name: Some(name.into()),
        number: Some(n),
        r#type: Some(ty as i32),
        type_name: type_name.map(|t| format!(".sc.game.telemetry.v1.{t}")),
        label: Some(label as i32),
        ..Default::default()
    }
}

fn msg(name: &str, fields: Vec<FieldDescriptorProto>) -> DescriptorProto {
    DescriptorProto {
        name: Some(name.into()),
        field: fields,
        ..Default::default()
    }
}

fn test_schema() -> FileDescriptorProto {
    use Label::{Optional as O, Repeated as R};
    let deploy = EnumDescriptorProto {
        name: Some("DeployState".into()),
        value: [
            "DEPLOY_STATE_UNSPECIFIED",
            "DEPLOY_STATE_RETRACTED",
            "DEPLOY_STATE_DEPLOYING",
            "DEPLOY_STATE_DEPLOYED",
        ]
        .iter()
        .enumerate()
        .map(|(i, n)| EnumValueDescriptorProto {
            name: Some(n.to_string()),
            number: Some(i as i32),
            ..Default::default()
        })
        .collect(),
        ..Default::default()
    };
    FileDescriptorProto {
        name: Some("sc/game/telemetry/v1/api.proto".into()),
        package: Some("sc.game.telemetry.v1".into()),
        syntax: Some("proto3".into()),
        enum_type: vec![deploy],
        message_type: vec![
            msg(
                "FlightState",
                vec![
                    field("is_landed", 1, Type::Bool, None, O),
                    field("gear", 2, Type::Enum, Some("DeployState"), O),
                ],
            ),
            msg(
                "Flight",
                vec![field("state", 1, Type::Message, Some("FlightState"), O)],
            ),
            msg(
                "Shields",
                vec![
                    field("level", 1, Type::Float, None, O),
                    field("faces", 2, Type::Float, None, R),
                ],
            ),
            msg(
                "VehicleState",
                vec![
                    field("class_name", 2, Type::String, None, O),
                    field("lights_enabled", 5, Type::Bool, None, O),
                    field("flight", 8, Type::Message, Some("Flight"), O),
                    field("shields", 10, Type::Message, Some("Shields"), O),
                ],
            ),
            msg(
                "VehicleFrame",
                vec![field("state", 2, Type::Message, Some("VehicleState"), O)],
            ),
            msg("TelemetryStreamRequest", vec![]),
            msg(
                "TelemetryStreamResponse",
                vec![field("vehicle", 3, Type::Message, Some("VehicleFrame"), O)],
            ),
        ],
        service: vec![ServiceDescriptorProto {
            name: Some("GameTelemetryService".into()),
            method: vec![MethodDescriptorProto {
                name: Some("TelemetryStream".into()),
                input_type: Some(".sc.game.telemetry.v1.TelemetryStreamRequest".into()),
                output_type: Some(".sc.game.telemetry.v1.TelemetryStreamResponse".into()),
                server_streaming: Some(true),
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// The descriptor sits in the middle of unrelated bytes, like in an exe.
fn fake_exe() -> Vec<u8> {
    let mut blob = vec![0x90u8; 4096];
    blob.extend_from_slice(b"\x00\x00some/other/file.proto\x00\x0a\x05junk");
    blob.extend(test_schema().encode_to_vec());
    blob.extend_from_slice(&[0xff, 0xff, 0x00, 0x13, 0x37]);
    blob.extend(vec![0xccu8; 1024]);
    blob
}

#[test]
fn extracts_schema_from_exe_bytes() {
    let files = schema::extract(&fake_exe());
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].name(), "sc/game/telemetry/v1/api.proto");
    let pool = schema::pool_from(files).unwrap();
    assert!(crate::client::stream_types(&pool).is_some());
}

#[test]
fn schema_is_cached_per_exe() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("StarCitizen.exe");
    std::fs::write(&exe, fake_exe()).unwrap();
    schema::load(&exe, &dir.path().join("cache")).unwrap();
    let cached: Vec<_> = std::fs::read_dir(dir.path().join("cache"))
        .unwrap()
        .collect();
    assert_eq!(cached.len(), 1);
    schema::load(&exe, &dir.path().join("cache")).unwrap();
}

#[test]
fn frame_flattens_to_signals_and_aliases() {
    let pool = schema::pool_from(schema::extract(&fake_exe())).unwrap();
    let get = |n: &str| {
        pool.get_message_by_name(&format!("sc.game.telemetry.v1.{n}"))
            .unwrap()
    };

    let mut fs = DynamicMessage::new(get("FlightState"));
    fs.set_field_by_name("gear", Value::EnumNumber(3));
    let mut flight = DynamicMessage::new(get("Flight"));
    flight.set_field_by_name("state", Value::Message(fs));
    let mut shields = DynamicMessage::new(get("Shields"));
    shields.set_field_by_name("level", Value::F32(0.5));
    shields.set_field_by_name(
        "faces",
        Value::List(vec![Value::F32(0.25), Value::F32(1.0)]),
    );
    let mut vs = DynamicMessage::new(get("VehicleState"));
    vs.set_field_by_name("class_name", Value::String("RSI_Perseus".into()));
    vs.set_field_by_name("lights_enabled", Value::Bool(true));
    vs.set_field_by_name("flight", Value::Message(flight));
    vs.set_field_by_name("shields", Value::Message(shields));
    let mut vf = DynamicMessage::new(get("VehicleFrame"));
    vf.set_field_by_name("state", Value::Message(vs));
    let mut frame = DynamicMessage::new(get("TelemetryStreamResponse"));
    frame.set_field_by_name("vehicle", Value::Message(vf));

    // through the wire format, like a real stream
    let frame = DynamicMessage::decode(
        get("TelemetryStreamResponse"),
        frame.encode_to_vec().as_slice(),
    )
    .unwrap();
    let flat = flatten::flatten(&frame, &mut Default::default());
    assert_eq!(
        flat.get("vehicle.state.flight.state.gear"),
        Some(&Signal::Text("deployed".into()))
    );
    assert_eq!(
        flat.get("vehicle.state.flight.state.is_landed"),
        Some(&Signal::Bool(false))
    );

    let a = flatten::aliases(&flat);
    assert_eq!(a.get("gear"), Some(&Signal::Text("deployed".into())));
    assert_eq!(a.get("lights"), Some(&Signal::Bool(true)));
    assert_eq!(a.get("ship"), Some(&Signal::Text("RSI_Perseus".into())));
    assert_eq!(a.get("shield.0"), Some(&Signal::Num(0.25)));
    assert_eq!(a.get("in_ship"), Some(&Signal::Bool(true)));

    // on foot: no vehicle section at all
    let empty = DynamicMessage::new(get("TelemetryStreamResponse"));
    let a = flatten::aliases(&flatten::flatten(&empty, &mut Default::default()));
    assert_eq!(a.get("in_ship"), Some(&Signal::Bool(false)));
    assert!(!a.contains_key("gear"));
}
