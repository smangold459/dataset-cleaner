use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TrainingRecord {
    pub prompt: String,
    pub completion: String,
    #[serde(default)]
    pub source: Option<String>,
}

impl TrainingRecord {
    pub fn is_valid(&self, min_prompt_length: usize) -> bool {
        self.prompt.chars().count() >= min_prompt_length 
    }
}
