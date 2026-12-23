use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "dataset-cleaner",
    about = "Clean and validate ML JSONL datasets, primarily for prompt-based
             LLM training.",
)]
pub struct Args {
    /// Path to raw input .jsonl file
    #[arg(short, long)]
    pub input: PathBuf,

    /// Path to write cleaned .jsonl records
    #[arg(short, long)]
    pub output: PathBuf,

    /// Minimum character length for a valid prompt 
    #[arg(short, long, default_value = "10")]
    pub min_prompt_length: usize,
}