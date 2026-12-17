use crate::models::{DiagnosisStatusResponse, StepProgress};
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};

pub struct DiagnosisProgress {
    pub status: String,
    pub steps: Vec<StepProgress>,
}

pub struct AppState {
    pub db: Mutex<Connection>,
    pub diagnosis_progress: Mutex<HashMap<String, DiagnosisProgress>>,
    pub cancelled_diagnoses: Mutex<HashSet<String>>,
}

impl AppState {
    pub fn set_status(&self, id: &str, status: &str, steps: Option<Vec<StepProgress>>) {
        let mut map = self.diagnosis_progress.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = map.entry(id.to_string()).or_insert(DiagnosisProgress {
            status: status.to_string(),
            steps: vec![],
        });
        entry.status = status.to_string();
        if let Some(s) = steps {
            entry.steps = s;
        }
    }

    pub fn push_step(&self, id: &str, step_id: &str, title: &str, status: &str) {
        let mut map = self.diagnosis_progress.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = map.entry(id.to_string()).or_insert(DiagnosisProgress {
            status: "collecting".to_string(),
            steps: vec![],
        });
        if !entry.steps.iter().any(|s| s.id == step_id) {
            entry.steps.push(StepProgress {
                id: step_id.to_string(),
                title: title.to_string(),
                status: status.to_string(),
                duration_ms: 0,
                error: None,
            });
        }
    }

    pub fn update_step(&self, id: &str, step_id: &str, status: &str, duration_ms: i64, error: Option<String>) {
        let mut map = self.diagnosis_progress.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(entry) = map.get_mut(id) {
            for step in &mut entry.steps {
                if step.id == step_id {
                    step.status = status.to_string();
                    step.duration_ms = duration_ms;
                    step.error = error.clone();
                }
            }
        }
    }

    pub fn get_progress(&self, id: &str) -> DiagnosisStatusResponse {
        let map = self.diagnosis_progress.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(p) = map.get(id) {
            return DiagnosisStatusResponse {
                status: p.status.clone(),
                steps: p.steps.clone(),
            };
        }
        DiagnosisStatusResponse {
            status: "unknown".to_string(),
            steps: vec![],
        }
    }

    pub fn mark_cancelled(&self, id: &str) {
        let mut set = self.cancelled_diagnoses.lock().unwrap_or_else(PoisonError::into_inner);
        set.insert(id.to_string());
    }

    pub fn is_cancelled(&self, id: &str) -> bool {
        let set = self.cancelled_diagnoses.lock().unwrap_or_else(PoisonError::into_inner);
        set.contains(id)
    }

    pub fn clear_cancelled(&self, id: &str) {
        let mut set = self.cancelled_diagnoses.lock().unwrap_or_else(PoisonError::into_inner);
        set.remove(id);
    }
}
