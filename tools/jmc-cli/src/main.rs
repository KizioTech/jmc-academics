//! `jmc` - the command-line tool for JMC Academics.

mod build;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
jmc - JMC Academics content tool

USAGE:
    jmc validate <folder>
    jmc build <folder> --out <dir> [--previous-manifest <manifest.json>] [--include-drafts]

COMMANDS:
    validate <folder>    Check every Markdown file under <folder>
    build <folder>       Validate and build the static site into --out

OPTIONS:
    --include-drafts     Also build and render draft resources (for checks only)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("validate") => match args.get(1) {
            Some(folder) if args.len() == 2 && !folder.starts_with('-') => {
                validate(PathBuf::from(folder))
            }
            _ => {
                eprintln!("usage: jmc validate <folder>");
                ExitCode::from(2)
            }
        },
        Some("build") => build_command(&args[1..]),
        Some("-h" | "--help" | "help") => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("jmc: unknown command '{other}'\n\n{USAGE}");
            ExitCode::from(2)
        }
        None => {
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn display_path(path: &std::path::Path) -> String {
    let text = path.display().to_string();
    // Canonical paths on Windows start with a verbatim prefix; hide it.
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        if rest.as_bytes().get(1) == Some(&b':') {
            return rest.to_owned();
        }
    }
    text
}

fn validate(folder: PathBuf) -> ExitCode {
    let report = match jmc_validate::validate_folder(&folder) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("ERROR {}", err);
            return ExitCode::from(2);
        }
    };

    for file in &report.files {
        let shown = display_path(&file.path);
        if file.issues.is_empty() {
            println!("OK    {shown}");
        } else {
            println!("ERROR {shown}");
            for issue in &file.issues {
                println!("      - {issue}");
            }
        }
    }

    let failures = report.error_files();
    if failures > 0 {
        eprintln!(
            "{failures} file(s) failed validation ({} issue(s))",
            report.total_issues()
        );
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn build_command(args: &[String]) -> ExitCode {
    let mut folder: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut previous_manifest: Option<PathBuf> = None;
    let mut include_drafts = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("usage: jmc build <folder> --out <dir> [--previous-manifest <manifest.json>] [--include-drafts]");
                    return ExitCode::from(2);
                };
                out = Some(PathBuf::from(value));
                index += 2;
            }
            "--previous-manifest" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("usage: jmc build <folder> --out <dir> [--previous-manifest <manifest.json>] [--include-drafts]");
                    return ExitCode::from(2);
                };
                previous_manifest = Some(PathBuf::from(value));
                index += 2;
            }
            "--include-drafts" => {
                include_drafts = true;
                index += 1;
            }
            value if value.starts_with('-') => {
                eprintln!("jmc build: unknown option '{value}'\n\n{USAGE}");
                return ExitCode::from(2);
            }
            value => {
                if folder.is_some() {
                    eprintln!("usage: jmc build <folder> --out <dir> [--previous-manifest <manifest.json>] [--include-drafts]");
                    return ExitCode::from(2);
                }
                folder = Some(PathBuf::from(value));
                index += 1;
            }
        }
    }
    let (Some(folder), Some(out)) = (folder, out) else {
        eprintln!("usage: jmc build <folder> --out <dir> [--previous-manifest <manifest.json>] [--include-drafts]");
        return ExitCode::from(2);
    };

    match build::run(&folder, &out, previous_manifest.as_deref(), include_drafts) {
        Ok(summary) => {
            println!(
                "Built {} resource(s), {} page(s), {} image(s) to {} ({} files, {} KB)",
                summary.resources,
                summary.pages,
                summary.images,
                out.display(),
                summary.files,
                summary.bytes.div_ceil(1024)
            );
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for error in &errors {
                eprintln!("ERROR {error}");
            }
            eprintln!(
                "build failed with {} error(s); nothing was written",
                errors.len()
            );
            ExitCode::from(1)
        }
    }
}
