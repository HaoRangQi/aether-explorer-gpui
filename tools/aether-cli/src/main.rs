use aether_files::{CancelToken, Location, NameQuery, Navigation, fs};
use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, Subcommand};
use std::{
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(
    name = "aether",
    version,
    about = "Browse local files without a desktop session"
)]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// List entries, optionally filtering names (case insensitive).
    Ls {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(short = 'a', long)]
        hidden: bool,
        #[arg(short, long, default_value = "")]
        query: String,
    },
    /// Inspect a file, directory or symbolic link.
    Info { path: PathBuf },
    /// Navigate interactively or read commands from stdin.
    Browse {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(short = 'a', long)]
        hidden: bool,
    },
}

fn printable(value: &str) -> String {
    let mut text = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_control() {
            text.extend(ch.escape_default());
        } else {
            text.push(ch);
        }
    }
    text
}

fn list(path: &Path, hidden: bool, query: &str) -> Result<()> {
    let query = NameQuery::new(query);
    let mut entries = fs::list_directory(path, hidden, &CancelToken::new())?;
    entries.retain(|entry| query.matches(entry, None));
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    let mut out = io::stdout().lock();
    for entry in entries {
        writeln!(
            out,
            "{}{}",
            printable(&entry.display_name),
            if entry.is_dir { "/" } else { "" }
        )?;
    }
    Ok(())
}

fn info(path: &Path) -> Result<()> {
    let entry = fs::metadata(path)?;
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "{}\t{:?}",
        printable(&path.to_string_lossy()),
        entry.kind
    )?;
    if let Some(bytes) = entry.size_bytes {
        writeln!(out, "{bytes} bytes")?;
    }
    Ok(())
}

fn directory(path: &Path) -> Result<Location> {
    let path = path
        .canonicalize()
        .map_err(|e| aether_files::AppError::from_io(&e, path))?;
    ensure!(fs::metadata(&path)?.is_dir, "Expected a directory");
    std::fs::read_dir(&path).map_err(|e| aether_files::AppError::from_io(&e, &path))?;
    Ok(Location::Local(path))
}

fn command(nav: &mut Navigation, line: &str, hidden: bool) -> Result<()> {
    let path = nav
        .target(0)
        .context("No current directory")?
        .local_path()?;
    let (op, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let rest = rest.trim_start();
    match op {
        "pwd" if rest.is_empty() => {
            writeln!(io::stdout(), "{}", printable(&path.to_string_lossy()))?
        }
        "ls" => list(path, hidden, rest)?,
        "info" if !rest.is_empty() => info(&path.join(rest))?,
        "cd" if !rest.is_empty() => nav.record(directory(&path.join(rest))?),
        "back" | "forward" if rest.is_empty() => {
            let delta = if op == "back" { -1 } else { 1 };
            let next = nav.target(delta).context("End of history")?.local_path()?;
            directory(next)?;
            nav.step(delta);
        }
        "help" => writeln!(
            io::stdout(),
            "ls [query] | info PATH | cd PATH | back | forward | pwd | quit"
        )?,
        "" => (),
        _ => bail!("Invalid command. Type help for available commands."),
    }
    Ok(())
}

fn browse(path: &Path, hidden: bool) -> Result<()> {
    let mut nav = Navigation::new(directory(path)?);
    let input = io::stdin();
    let mut line = String::new();
    loop {
        if input.is_terminal() {
            let current = nav
                .target(0)
                .context("No current directory")?
                .local_path()?;
            eprint!("{} > ", printable(&current.to_string_lossy()));
            io::stderr().flush()?;
        }
        line.clear();
        if input.read_line(&mut line)? == 0 || matches!(line.trim(), "quit" | "exit") {
            return Ok(());
        }
        if let Err(error) = command(&mut nav, line.trim(), hidden) {
            eprintln!("{error}");
        }
    }
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Action::Ls {
            path,
            hidden,
            query,
        } => list(&path, hidden, &query),
        Action::Info { path } => info(&path),
        Action::Browse { path, hidden } => browse(&path, hidden),
    }
}
