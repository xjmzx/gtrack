//! gtrack's scan without the window — the same code the app calls, printed as
//! text. Useful for checking the scanner against a real machine, and for a
//! quick sweep over ssh where no GUI exists.
//!
//!   cargo run --release --example scan            # local refs only
//!   cargo run --release --example scan -- --fetch # fetch tracked remotes first
//!   cargo run --release --example scan -- --upstream [--fetch]  # the upstream tab
//!
//! Use `--release`. Without it this is a debug build, and the dev/release
//! split means a debug build reads `gtrack.dev.json` while the installed app
//! reads `gtrack.json` — so a plain `cargo run` quietly reports on a different
//! configuration than the window shows.

fn main() {
    let fetch = std::env::args().any(|a| a == "--fetch");
    // Read the same config the installed app reads, so this and the window
    // agree. Falls back to defaults when there is no config file, which is
    // also what the app does.
    let cfg = match gtrack_lib::config::platform_config_dir() {
        Some(dir) => match gtrack_lib::config::load(&dir) {
            Ok(c) => {
                println!("config: {}", dir.display());
                c
            }
            Err(e) => {
                eprintln!("config unreadable ({e}) — using defaults");
                gtrack_lib::config::Config::default()
            }
        },
        None => gtrack_lib::config::Config::default(),
    };
    if let Err(e) = gtrack_lib::scan::check_git() {
        eprintln!("{e}");
        std::process::exit(1);
    }
    if std::env::args().any(|a| a == "--upstream") {
        upstream(&cfg, fetch);
        return;
    }
    let mut rows = gtrack_lib::scan::scan(&cfg, fetch);
    // Group contiguously, or a group's header prints once per run of rows.
    // Archives last, as the window has them, under a heading of their own.
    let is_archived = |r: &gtrack_lib::scan::RepoStatus| r.flags.iter().any(|f| f == "archive");
    rows.sort_by(|a, b| (is_archived(a), &a.group, &a.name).cmp(&(is_archived(b), &b.group, &b.name)));

    let mut group = String::new();
    for r in &rows {
        let heading = if is_archived(r) { "archived" } else { r.group.as_str() };
        if heading != group {
            group = heading.to_string();
            println!("\n== {group}");
        }
        let v = [&r.versions.package, &r.versions.cargo, &r.versions.tauri]
            .into_iter()
            .flatten()
            .next()
            .cloned()
            .unwrap_or_else(|| "—".into());
        let tag = r.latest_tag.clone().unwrap_or_else(|| "untagged".into());
        let since = r.commits_since_tag.filter(|n| *n > 0).map(|n| format!("+{n}")).unwrap_or_default();
        // Beside the flags, not among them: private is not a finding.
        let private = if r.visibility == Some(gtrack_lib::scan::Visibility::Private) { " · private" } else { "" };
        println!(
            "  {:<24} {:<14} {:<18} {:<4} {}{private}",
            r.name, v, tag, since,
            // Beside the flags too: the row is `no push` either way.
            r.due.iter().map(|v| format!("{v} due")).chain(
                if r.flags.is_empty() { vec!["clean".to_string()] } else { r.flags.clone() }
            ).collect::<Vec<_>>().join(", ")
        );
    }
    // An archive is a state, not a finding: counting it as one would report a
    // machine with nothing wrong as having something wrong, every single run.
    let findings = rows.iter().filter(|r| r.flags.iter().any(|f| f != "archive")).count();
    let archived = rows.iter().filter(|r| r.flags.iter().any(|f| f == "archive")).count();
    print!("\n{} repos, {findings} with findings", rows.len());
    if archived > 0 {
        print!(", {archived} archived");
    }
    if !cfg.retired.is_empty() {
        print!(", {} retired", cfg.retired.len());
    }
    println!();

    // Notes about trees that are deliberately gone. Printed last and only when
    // there are any: on a sweep over ssh this is the half of the picture no
    // amount of looking at the filesystem could give.
    if !cfg.retired.is_empty() {
        println!("\n== retired");
        let mut tombs: Vec<_> = cfg.retired.iter().collect();
        tombs.sort_by(|a, b| (&b.removed, &a.name).cmp(&(&a.removed, &b.name)));
        for t in tombs {
            // A name recorded as deleted that is nonetheless on disk is a
            // contradiction, and saying so is more use than picking a side.
            let here = if rows.iter().any(|r| r.name == t.name) { " [ON DISK]" } else { "" };
            println!(
                "  {:<24} {:<12}{here} {}",
                t.name,
                t.removed.as_deref().unwrap_or("—"),
                t.note.as_deref().unwrap_or("")
            );
        }
    }
}

/// The upstream tab, as text: one line per tracked clone, grouped by category.
fn upstream(cfg: &gtrack_lib::config::Config, fetch: bool) {
    let rows = gtrack_lib::upstream::scan(cfg, fetch);
    let mut group = String::new();
    for r in &rows {
        if r.group != group {
            group = r.group.clone();
            println!("\n== {group}");
        }
        let at = r.branch.clone().or_else(|| r.detached_at.clone()).unwrap_or_else(|| "—".into());
        let last = r.upstream_date.clone().unwrap_or_else(|| "—".into());
        println!(
            "  {:<40} {:<14} {:<11} {}",
            r.name, at, last,
            if r.flags.is_empty() { "in sync".to_string() } else { r.flags.join(", ") }
        );
    }
    // Inactive and detached are states; everything else is something to do.
    let states = ["inactive", "detached"];
    let findings = rows.iter().filter(|r| r.flags.iter().any(|f| !states.contains(&f.as_str()))).count();
    let inactive = rows.iter().filter(|r| r.flags.iter().any(|f| f == "inactive")).count();
    println!(
        "\n{} clones, {findings} not in sync, {inactive} inactive — {}",
        rows.len(),
        if fetch { "fetched just now" } else { "local refs only, behind may be stale" }
    );
}
