use std::{env, fs, process};
fn main() {
 let Some(path) = env::args().nth(1) else { eprintln!("usage: log-parser <file>"); process::exit(2); };
 let text = match fs::read_to_string(&path) { Ok(t) => t, Err(e) => { eprintln!("{path}: {e}"); process::exit(1); } };
 let mut total=0usize; let mut errors=0usize; let mut warnings=0usize; let mut info=0usize;
 for (i,line) in text.lines().enumerate() { total+=1; let upper=line.to_ascii_uppercase(); if upper.contains("ERROR") { errors+=1; } else if upper.contains("WARN") { warnings+=1; } else if upper.contains("INFO") { info+=1; } if line.trim().is_empty() { continue; } let level=if upper.contains("ERROR") {"ERROR"} else if upper.contains("WARN") {"WARN"} else if upper.contains("INFO") {"INFO"} else {"OTHER"}; println!("{:>5} [{level}] {}", i+1, line); }
 println!("\nsummary: {total} lines, {errors} errors, {warnings} warnings, {info} info");
}
