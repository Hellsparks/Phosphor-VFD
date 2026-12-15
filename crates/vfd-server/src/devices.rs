//! Device approval.
//!
//! The access key in the pairing link proves a device saw the QR code. With
//! approval on, a new device also has to be accepted once in the host window,
//! so a photo of the QR code alone is not enough. Approved devices are stored
//! by a random token the panel generates and keeps in localStorage.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tokio::sync::{oneshot, watch};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeviceRecord {
    pub token: String,
    pub name: String,
    /// Unix seconds.
    pub approved_at: u64,
    pub last_seen: u64,
}

/// What the host window shows. Tokens are shortened; the full token never leaves the server.
#[derive(Debug, Clone, Serialize)]
pub struct DeviceView {
    pub id: String,
    pub name: String,
    pub approved_at: u64,
    pub last_seen: u64,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceList {
    pub require_approval: bool,
    pub approved: Vec<DeviceView>,
    pub pending: Vec<DeviceView>,
}

pub enum Admission {
    Allowed,
    Wait(oneshot::Receiver<bool>),
}

pub struct Devices {
    require: bool,
    path: Option<PathBuf>,
    approved: Vec<DeviceRecord>,
    /// Trusted for this run only, never saved or listed.
    session: Vec<DeviceRecord>,
    pending: HashMap<String, (String, u64, Vec<oneshot::Sender<bool>>)>,
    online: HashMap<String, usize>,
    pending_count: watch::Sender<usize>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Public id for a token: enough to tell devices apart, useless to connect with.
pub fn short_id(token: &str) -> String {
    token.chars().take(6).collect()
}

fn clean_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control()).take(40).collect();
    if n.trim().is_empty() {
        "device".into()
    } else {
        n.trim().to_string()
    }
}

impl Devices {
    /// `path` is where approved devices are stored; `None` keeps them in memory.
    pub fn new(require: bool, path: Option<PathBuf>) -> Self {
        let approved = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Devices {
            require,
            path,
            approved,
            session: Vec::new(),
            pending: HashMap::new(),
            online: HashMap::new(),
            pending_count: watch::channel(0).0,
        }
    }

    pub fn watch_pending(&self) -> watch::Receiver<usize> {
        self.pending_count.subscribe()
    }

    fn save(&self) {
        if let Some(p) = &self.path {
            if let Ok(t) = serde_json::to_string_pretty(&self.approved) {
                let tmp = p.with_extension("tmp");
                if std::fs::write(&tmp, t).is_ok() {
                    let _ = std::fs::rename(tmp, p);
                }
            }
        }
    }

    fn bump(&self) {
        let _ = self.pending_count.send(self.pending.len());
    }

    pub fn set_require(&mut self, on: bool) {
        self.require = on;
        if !on {
            let ids: Vec<String> = self.pending.keys().map(|t| short_id(t)).collect();
            for id in ids {
                self.decide(&id, true);
            }
        }
    }

    /// Approve a token for this run only (the host's own editor window).
    pub fn trust(&mut self, token: &str, name: &str) {
        if !self.approved.iter().any(|d| d.token == token) {
            self.session.push(DeviceRecord {
                token: token.into(),
                name: name.into(),
                approved_at: now(),
                last_seen: now(),
            });
        }
    }

    /// Called after the access key matched.
    pub fn admit(&mut self, token: &str, name: &str) -> Admission {
        let name = clean_name(name);
        if self.session.iter().any(|d| d.token == token) {
            return Admission::Allowed;
        }
        if let Some(d) = self.approved.iter_mut().find(|d| d.token == token) {
            d.last_seen = now();
            d.name = name;
            self.save();
            return Admission::Allowed;
        }
        if !self.require {
            return Admission::Allowed;
        }
        let (tx, rx) = oneshot::channel();
        let entry = self
            .pending
            .entry(token.to_string())
            .or_insert_with(|| (name.clone(), now(), Vec::new()));
        entry.0 = name;
        entry.2.push(tx);
        self.bump();
        Admission::Wait(rx)
    }

    /// The waiting connection went away before a decision.
    pub fn abandon(&mut self, token: &str) {
        if let Some(e) = self.pending.get_mut(token) {
            e.2.retain(|tx| !tx.is_closed());
            if e.2.is_empty() {
                self.pending.remove(token);
                self.bump();
            }
        }
    }

    /// Approve or deny a pending device by its short id.
    pub fn decide(&mut self, id: &str, approve: bool) -> bool {
        let Some(token) = self.pending.keys().find(|t| short_id(t) == id).cloned() else {
            return false;
        };
        let (name, _, waiters) = self.pending.remove(&token).expect("present");
        if approve {
            let t = now();
            self.approved.push(DeviceRecord {
                token,
                name,
                approved_at: t,
                last_seen: t,
            });
            self.save();
        }
        for w in waiters {
            let _ = w.send(approve);
        }
        self.bump();
        true
    }

    /// Remove an approved device. Returns its token so live connections can be closed.
    pub fn forget(&mut self, id: &str) -> Option<String> {
        let pos = self
            .approved
            .iter()
            .position(|d| short_id(&d.token) == id)?;
        let d = self.approved.remove(pos);
        self.save();
        Some(d.token)
    }

    pub fn connected(&mut self, token: &str) {
        *self.online.entry(token.to_string()).or_default() += 1;
    }

    pub fn disconnected(&mut self, token: &str) {
        if let Some(n) = self.online.get_mut(token) {
            *n -= 1;
            if *n == 0 {
                self.online.remove(token);
            }
        }
    }

    pub fn list(&self) -> DeviceList {
        let mut approved: Vec<DeviceView> = self
            .approved
            .iter()
            .map(|d| DeviceView {
                id: short_id(&d.token),
                name: d.name.clone(),
                approved_at: d.approved_at,
                last_seen: d.last_seen,
                online: self.online.contains_key(&d.token),
            })
            .collect();
        approved.sort_by(|a, b| b.online.cmp(&a.online).then(b.last_seen.cmp(&a.last_seen)));
        let pending = self
            .pending
            .iter()
            .map(|(t, (name, since, _))| DeviceView {
                id: short_id(t),
                name: name.clone(),
                approved_at: 0,
                last_seen: *since,
                online: true,
            })
            .collect();
        DeviceList {
            require_approval: self.require,
            approved,
            pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approve_persists_and_admits_next_time() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("devices.json");
        let mut d = Devices::new(true, Some(path.clone()));
        let Admission::Wait(mut rx) = d.admit("tok-abcdef-123", "ipad") else {
            panic!("should wait")
        };
        assert_eq!(d.list().pending.len(), 1);
        assert!(d.decide("tok-ab", true));
        assert_eq!(rx.try_recv(), Ok(true));
        let mut d = Devices::new(true, Some(path));
        assert!(matches!(
            d.admit("tok-abcdef-123", "ipad"),
            Admission::Allowed
        ));
        assert_eq!(d.list().approved[0].name, "ipad");
    }

    #[test]
    fn deny_and_forget() {
        let mut d = Devices::new(true, None);
        let Admission::Wait(mut rx) = d.admit("zzzzzz-1", "phone") else {
            panic!()
        };
        d.decide("zzzzzz", false);
        assert_eq!(rx.try_recv(), Ok(false));
        assert!(matches!(d.admit("zzzzzz-1", "phone"), Admission::Wait(_)));
        d.decide("zzzzzz", true);
        assert_eq!(d.forget("zzzzzz").as_deref(), Some("zzzzzz-1"));
        assert!(d.list().approved.is_empty());
    }

    #[test]
    fn open_mode_admits_everyone() {
        let mut d = Devices::new(false, None);
        assert!(matches!(d.admit("x", "y"), Admission::Allowed));
    }
}
