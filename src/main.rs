use lc_solve::{slug, solve, HELP};
use std::env;
fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let link = args.next().ok_or(HELP)?;
    if matches!(link.as_str(), "-h" | "--help") {
        println!("{HELP}");
        return Ok(());
    }
    slug(&link)?;
    let lang = args.next().unwrap_or_else(|| "rust".into());
    if args.next().is_some() {
        return Err(HELP.into());
    }
    let key = env::var("OPENAI_API_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .ok_or("Set OPENAI_API_KEY first")?;
    println!("{}", solve(&link, &lang, &key)?);
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("lc-solve: {e}");
        std::process::exit(1)
    }
}
