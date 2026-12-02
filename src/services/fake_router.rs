use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::RouterOps;
use crate::mikrotik::{MtError, Record};

#[derive(Default)]
pub(crate) struct FakeRouter {
    rows: HashMap<String, Vec<Record>>,
    pub(super) counts: HashMap<String, u64>,
    pub(super) add_error: Option<(usize, MtError)>,
    ids: Arc<AtomicUsize>,
    calls: Arc<Mutex<Vec<String>>>,
}

impl FakeRouter {
    pub(crate) fn with_rows(path: &str, rows: Vec<Record>) -> Self {
        let mut router = Self::default();
        router.rows.insert(path.to_string(), rows);
        router
    }

    pub(crate) fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn note(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }
}

impl RouterOps for FakeRouter {
    async fn read(&mut self, path: &str, params: &[(&str, &str)]) -> Result<Vec<Record>, MtError> {
        self.note(format!("read {path} {}", params.len()));
        Ok(self.rows.get(path).cloned().unwrap_or_default())
    }

    async fn write(&mut self, path: &str, params: &[(&str, &str)]) -> Result<(), MtError> {
        self.note(format!("write {path} {}", params.len()));
        Ok(())
    }

    async fn add(&mut self, path: &str, params: &[(&str, &str)]) -> Result<String, MtError> {
        self.note(format!("add {path} {}", params.len()));
        let n = self.ids.fetch_add(1, Ordering::SeqCst) + 1;
        if self.add_error.as_ref().is_some_and(|(at, _)| *at == n) {
            return Err(self.add_error.take().unwrap().1);
        }
        let id = format!("*{n}");
        if let Some(base) = path.strip_suffix("/add") {
            let mut record = Record::new();
            record.insert(".id", id.clone());
            for &(key, value) in params {
                record.insert(key, value.to_owned());
            }
            self.rows
                .entry(format!("{base}/print"))
                .or_default()
                .push(record);
        }
        Ok(id)
    }

    async fn set(&mut self, path: &str, id: &str, params: &[(&str, &str)]) -> Result<(), MtError> {
        self.note(format!("set {path} {id} {}", params.len()));
        Ok(())
    }

    async fn remove(&mut self, path: &str, id: &str) -> Result<(), MtError> {
        self.note(format!("remove {path} {id}"));
        Ok(())
    }

    async fn count(&mut self, path: &str) -> Result<u64, MtError> {
        self.note(format!("count {path}"));
        Ok(self.counts.get(path).copied().unwrap_or(0))
    }
}
