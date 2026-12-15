//! Turn a telemetry frame into flat, named signals.
//!
//! Every field becomes a dotted path (`vehicle.state.flight.state.gear`).
//! Enum values lose their common prefix and are lower-cased
//! (`VEHICLE_COMPONENT_DEPLOYMENT_STATE_DEPLOYED` becomes `deployed`).
//! [`aliases`] then picks short names panels use (`gear`, `lights`, ...).

use std::collections::{BTreeMap, HashMap};

use prost_reflect::{DynamicMessage, EnumDescriptor, Kind, ReflectMessage, Value};
use vfd_core::protocol::Signal;

pub type Flat = BTreeMap<String, Signal>;

/// Short enum names, memoised per enum type.
#[derive(Default)]
pub struct EnumNames(HashMap<String, Vec<(i32, String)>>);

impl EnumNames {
    fn name(&mut self, e: &EnumDescriptor, n: i32) -> String {
        let names = self.0.entry(e.full_name().to_string()).or_insert_with(|| {
            let all: Vec<String> = e.values().map(|v| v.name().to_string()).collect();
            let prefix = common_prefix(&all);
            e.values()
                .map(|v| (v.number(), v.name()[prefix..].to_ascii_lowercase()))
                .collect()
        });
        names
            .iter()
            .find(|(k, _)| *k == n)
            .map(|(_, s)| s.clone())
            .unwrap_or_else(|| n.to_string())
    }
}

/// Length of the shared `PREFIX_` of all names, cut at an underscore.
fn common_prefix(names: &[String]) -> usize {
    let Some(first) = names.first() else { return 0 };
    let mut len = first.len();
    for n in &names[1..] {
        len = len.min(
            first
                .bytes()
                .zip(n.bytes())
                .take_while(|(a, b)| a == b)
                .count(),
        );
    }
    first[..len].rfind('_').map(|i| i + 1).unwrap_or(0)
}

pub fn flatten(msg: &DynamicMessage, names: &mut EnumNames) -> Flat {
    let mut out = Flat::new();
    walk(msg, "", names, &mut out);
    out
}

fn join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{prefix}.{name}")
    }
}

fn walk(msg: &DynamicMessage, prefix: &str, names: &mut EnumNames, out: &mut Flat) {
    for field in msg.descriptor().fields() {
        let is_msg = matches!(field.kind(), Kind::Message(_));
        if (is_msg || field.supports_presence()) && !msg.has_field(&field) && !field.is_list() {
            continue;
        }
        if field.is_map() {
            continue;
        }
        let path = join(prefix, field.name());
        let value = msg.get_field(&field);
        match value.as_ref() {
            Value::List(items) => {
                for (i, v) in items.iter().enumerate() {
                    leaf(v, &field.kind(), &format!("{path}.{i}"), names, out);
                }
            }
            v => leaf(v, &field.kind(), &path, names, out),
        }
    }
}

fn leaf(v: &Value, kind: &Kind, path: &str, names: &mut EnumNames, out: &mut Flat) {
    let s = match v {
        Value::Message(m) => return walk(m, path, names, out),
        Value::Bool(b) => Signal::Bool(*b),
        Value::I32(n) => Signal::Num(*n as f64),
        Value::I64(n) => Signal::Num(*n as f64),
        Value::U32(n) => Signal::Num(*n as f64),
        Value::U64(n) => Signal::Num(*n as f64),
        Value::F32(n) => Signal::Num(*n as f64),
        Value::F64(n) => Signal::Num(*n),
        Value::String(s) => Signal::Text(s.clone()),
        Value::EnumNumber(n) => match kind {
            Kind::Enum(e) => Signal::Text(names.name(e, *n)),
            _ => Signal::Num(*n as f64),
        },
        _ => return,
    };
    out.insert(path.to_string(), s);
}

const V: &str = "vehicle.state";

/// Short names for the signals panels care about.
pub fn aliases(flat: &Flat) -> HashMap<String, Signal> {
    let mut out = HashMap::new();
    let mut alias = |name: &str, path: &str| {
        if let Some(v) = flat.get(path) {
            out.insert(name.to_string(), v.clone());
        }
    };
    let fl = format!("{V}.flight");
    alias("ship", &format!("{V}.class_name"));
    alias("gear", &format!("{fl}.state.gear"));
    alias("vtol", &format!("{fl}.state.vtol"));
    alias("landed", &format!("{fl}.state.is_landed"));
    alias("lights", &format!("{V}.lights_enabled"));
    alias("mode", &format!("{V}.master_mode.mode"));
    alias("mode.spooled", &format!("{V}.master_mode.spooled"));
    alias("hull", &format!("{V}.health"));
    alias("shield", &format!("{V}.shields.level"));
    for (name, field) in [
        ("speed", "speed"),
        ("fuel", "hydrogen_fuel"),
        ("qfuel", "quantum_fuel"),
        ("heading", "heading"),
        ("vspeed", "vertical_speed_indicator"),
        ("g", "g_meter.current"),
        ("boost", "boost.engaged"),
        ("boost.output", "boost.output"),
        ("boost.reserve", "boost.reserves"),
        ("boost.critical", "boost.critical"),
    ] {
        alias(name, &format!("{fl}.instruments.{field}"));
    }
    for f in [
        "powerplants",
        "engines",
        "weapons",
        "coolers",
        "life_support",
        "gravity_generators",
        "sensors",
        "shield_generators",
        "shield_emitters",
    ] {
        alias(&format!("power.{f}"), &format!("{V}.power.{f}"));
    }
    for (name, field) in [
        ("coupled", "ifcs_coupled"),
        ("esp", "ifcs_esp"),
        ("gsafe", "ifcs_g_safe"),
        ("cruise", "ifcs_cruise_mode"),
        ("limiter", "ifcs_speed_limiter"),
        ("proximity", "ifcs_proximity_assist"),
        ("gravity", "ifcs_gravity_compensation"),
        ("stability", "ifcs_stability"),
    ] {
        alias(
            &format!("ifcs.{name}"),
            &format!("{fl}.settings.{field}.enabled"),
        );
    }
    for a in [
        "pwr", "wpn", "thr", "shld", "cool", "qdrv", "radr", "prox", "hit", "misl",
    ] {
        alias(&format!("ann.{a}"), &format!("{V}.annunciators.{a}"));
    }
    alias("health", "actor.vitals.health.current");
    alias("oxygen", "actor.vitals.oxygen.current");
    alias("seat", "actor.state.crew_role");

    for i in 0..8 {
        alias(&format!("shield.{i}"), &format!("{V}.shields.faces.{i}"));
    }
    // altitude uses FLT_MAX when there is no reference body
    for (name, field) in [("altitude", "altitude"), ("radar", "radar_altitude")] {
        if let Some(Signal::Num(a)) = flat.get(&format!("{fl}.instruments.{field}")) {
            if a.abs() < 1e30 {
                out.insert(name.into(), Signal::Num(*a));
            }
        }
    }
    let in_ship = flat.keys().any(|k| k.starts_with("vehicle."));
    out.insert("in_ship".into(), Signal::Bool(in_ship));
    let seated =
        matches!(flat.get("actor.state.locomotion"), Some(Signal::Text(t)) if t == "seated");
    out.insert("seated".into(), Signal::Bool(seated));
    // countermeasures are a list of {type, amount}
    for i in 0..4 {
        let ty = flat.get(&format!("weapons.countermeasures.{i}.type"));
        let n = flat.get(&format!("weapons.countermeasures.{i}.amount"));
        if let (Some(Signal::Text(t)), Some(n)) = (ty, n) {
            out.insert(t.clone(), n.clone());
        }
    }
    out
}

/// Game events in a frame, as short log lines (`ENTER SEAT`).
pub fn events(flat: &Flat) -> Vec<String> {
    flat.iter()
        .filter(|(k, _)| k.starts_with("events.events.") && k.ends_with(".type"))
        .filter_map(|(_, v)| match v {
            Signal::Text(t) => Some(t.replace('_', " ").to_uppercase()),
            _ => None,
        })
        .collect()
}
