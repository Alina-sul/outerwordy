//! `ow`: the Outerwordy command line. Thin: parse arguments, call the core, print.

use std::io::Read;

use anyhow::{anyhow, bail, Context, Result};
use chrono::Utc;
use ow_core::{derive_stage, sigil, Config, Envelope, Project, SessionScanner, Stage, StageInput, Store};
use ow_core::{discover, github, repo};

const HELP: &str = "ow — outerwordy from the terminal

  ow init [--data DIR] [--user LOGIN] [--remote URL]   set up this machine and the data repo
  ow list [--stage now|blocked|ideas|shelf] [--json]   projects by stage
  ow show <id>                                         one project, with its creature
  ow paste [FILE] [--dry-run]                          apply an outerwordy/v1 block (stdin if no file)
  ow touch <id> [--next TEXT]                          mark work happening now
  ow wait <id> <on what>                               block on something outside the code
  ow unwait <id>                                       clear the block
  ow ship <id>                                         move to the shelf
  ow pin <id> [--off]                                  keep in Now
  ow archive <id>                                      drop it from every screen
  ow sync                                              pull, commit, push the data repo
  ow discover                                          git repos under the scan roots that are not projects yet
  ow add <path>                                        make a project from a local repo
  ow exclude <path>                                    never offer this repo again
  ow refresh [id]                                      pull plan progress from GitHub into the cache
  ow config [--lang en|he] [--terminal terminal|iterm|ghostty] [--theme auto|dark|light]
";

fn main() {
    if let Err(e) = run() {
        eprintln!("ow: {e:#}");
        std::process::exit(1);
    }
}

struct Args {
    positional: Vec<String>,
    flags: Vec<(String, Option<String>)>,
}

impl Args {
    fn parse(raw: Vec<String>) -> Args {
        let mut positional = Vec::new();
        let mut flags = Vec::new();
        let mut it = raw.into_iter().peekable();
        while let Some(a) = it.next() {
            if let Some(name) = a.strip_prefix("--") {
                let takes_value = !matches!(name, "json" | "dry-run" | "off" | "help");
                let value = if takes_value { it.next() } else { None };
                flags.push((name.to_owned(), value));
            } else {
                positional.push(a);
            }
        }
        Args { positional, flags }
    }
    fn flag(&self, name: &str) -> Option<&str> {
        self.flags.iter().find(|(n, _)| n == name).and_then(|(_, v)| v.as_deref())
    }
    fn has(&self, name: &str) -> bool {
        self.flags.iter().any(|(n, _)| n == name)
    }
    fn pos(&self, i: usize) -> Result<&str> {
        self.positional.get(i).map(String::as_str).ok_or_else(|| anyhow!("missing argument\n\n{HELP}"))
    }
}

fn run() -> Result<()> {
    let args = Args::parse(std::env::args().skip(1).collect());
    let cmd = args.positional.first().map(String::as_str).unwrap_or("help");
    if args.has("help") || cmd == "help" {
        print!("{HELP}");
        return Ok(());
    }
    let mut config = Config::load().context("reading config")?;
    match cmd {
        "init" => return init(&args, &mut config),
        "config" => return set_config(&args, &mut config),
        _ => {}
    }
    let store = Store::open(&config.data_dir);
    if !store.root().join("projects").exists() {
        bail!("no data repo at {}; run `ow init` first", config.data_dir.display());
    }
    match cmd {
        "list" => list(&args, &store),
        "show" => show(args.pos(1)?, &store),
        "paste" => paste(&args, &store, &config),
        "touch" => edit(args.pos(1)?, &store, &config, "touch", |p| {
            p.worked_at = Some(Utc::now());
            p.waiting_on = None;
            p.waiting_since = None;
            if let Some(next) = args.flag("next") {
                p.next = Some(next.to_owned());
            }
        }),
        "wait" => {
            let on = args.positional.get(2..).filter(|s| !s.is_empty()).map(|s| s.join(" ")).ok_or_else(|| anyhow!("ow wait <id> <on what>"))?;
            edit(args.pos(1)?, &store, &config, "wait", |p| {
                p.waiting_on = Some(on.clone());
                p.waiting_since = Some(Utc::now());
            })
        }
        "unwait" => edit(args.pos(1)?, &store, &config, "unwait", |p| {
            p.waiting_on = None;
            p.waiting_since = None;
        }),
        "ship" => edit(args.pos(1)?, &store, &config, "ship", |p| {
            p.shelved_at = Some(Utc::now().date_naive());
            p.waiting_on = None;
            p.waiting_since = None;
            p.pinned = false;
        }),
        "pin" => edit(args.pos(1)?, &store, &config, "pin", |p| p.pinned = !args.has("off")),
        "archive" => edit(args.pos(1)?, &store, &config, "archive", |p| p.archived = true),
        "sync" => {
            report(store.sync("ow: sync"));
            Ok(())
        }
        "discover" => discover_cmd(&store, &config),
        "add" => add_cmd(args.pos(1)?, &store, &config),
        "exclude" => {
            let mut c = config.clone();
            c.excluded_paths.push(args.pos(1)?.to_owned());
            c.save()?;
            println!("excluded {}", args.pos(1)?);
            Ok(())
        }
        "refresh" => refresh_cmd(args.positional.get(1).map(String::as_str), &store),
        other => bail!("unknown command `{other}`\n\n{HELP}"),
    }
}

fn init(args: &Args, config: &mut Config) -> Result<()> {
    if let Some(d) = args.flag("data") {
        config.data_dir = expand(d);
    }
    if let Some(u) = args.flag("user") {
        config.user = u.to_owned();
    }
    config.save()?;
    let store = Store::open(&config.data_dir);
    store.init()?;
    if let Some(remote) = args.flag("remote") {
        let out = std::process::Command::new("git")
            .args(["-C", &config.data_dir.to_string_lossy(), "remote", "add", "origin", remote])
            .output()?;
        if !out.status.success() {
            eprintln!("remote not added: {}", String::from_utf8_lossy(&out.stderr).trim());
        }
    }
    println!("data repo: {}\nuser: {}\nconfig: {}", config.data_dir.display(), config.user, Config::path().display());
    Ok(())
}

fn set_config(args: &Args, config: &mut Config) -> Result<()> {
    if let Some(l) = args.flag("lang") {
        if !matches!(l, "en" | "he") { bail!("lang must be en or he"); }
        config.lang = l.to_owned();
    }
    if let Some(t) = args.flag("terminal") {
        config.terminal = serde_json::from_value(serde_json::Value::String(t.to_owned())).context("terminal must be terminal, iterm or ghostty")?;
    }
    if let Some(t) = args.flag("theme") {
        if !matches!(t, "auto" | "dark" | "light") { bail!("theme must be auto, dark or light"); }
        config.theme = t.to_owned();
    }
    config.save()?;
    println!("{}", serde_json::to_string_pretty(config)?);
    Ok(())
}

fn expand(p: &str) -> std::path::PathBuf {
    match (p.strip_prefix("~/"), dirs_home()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => p.into(),
    }
}

fn dirs_home() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(Into::into)
}

fn stage_of(p: &Project, scanner: &SessionScanner) -> Stage {
    let last_session_at = p.local_path.as_deref().and_then(|lp| scanner.last_activity(lp));
    let last_commit_at = p.local_path.as_deref().and_then(repo::inspect).and_then(|r| r.last_commit_at);
    derive_stage(p, StageInput { last_session_at, last_commit_at, now: None })
}

fn discover_cmd(store: &Store, config: &Config) -> Result<()> {
    let (projects, _) = store.load_all()?;
    let known: Vec<String> = projects.iter().filter_map(|p| p.local_path.clone()).collect();
    for c in discover::scan(&config.scan_roots, &known, &config.excluded_paths) {
        println!("{:<28} {:<12} {:>4} commits  {}", c.path, c.info.suggested_domain.as_str(), c.info.commits, c.info.readme.clone().unwrap_or_default().chars().take(60).collect::<String>());
    }
    Ok(())
}

fn add_cmd(path: &str, store: &Store, config: &Config) -> Result<()> {
    let info = repo::inspect(path).ok_or_else(|| anyhow!("{path} is not a git repo"))?;
    let name = std::path::Path::new(path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let id = discover::slugify(&name);
    let text = serde_json::json!({ "schema": ow_core::SCHEMA, "op": "upsert", "project": {
        "id": id, "title": name, "domain": info.suggested_domain, "description": info.readme,
        "repo": info.slug, "localPath": repo::contract_home(&repo::expand_home(path)) } }).to_string();
    let env = Envelope::parse(&text)?;
    let p = ow_core::apply_envelope(store.load(&id)?.as_ref(), &env, &config.user, "cli")?;
    store.save(&p)?;
    report(store.sync(&format!("{id}: added from local repo")));
    println!("added {id}");
    Ok(())
}

fn refresh_cmd(only: Option<&str>, store: &Store) -> Result<()> {
    let (projects, _) = store.load_all()?;
    let mut cache = ow_core::cache::Cache::load();
    for p in projects.iter().filter(|p| only.is_none_or(|o| o == p.id)) {
        let slug = p.repo.clone().or_else(|| p.local_path.as_deref().and_then(repo::inspect).and_then(|r| r.slug));
        let Some(slug) = slug else { continue };
        match github::plan(&slug) {
            Some(plan) => { cache.put(&format!("plan:{slug}"), &plan); println!("{:<22} {} / {} · {} open PRs", p.id, plan.done, plan.total, plan.open_prs); }
            None => println!("{:<22} (no GitHub access for {slug})", p.id),
        }
    }
    cache.save();
    Ok(())
}

fn list(args: &Args, store: &Store) -> Result<()> {
    let (projects, warnings) = store.load_all()?;
    for w in warnings { eprintln!("skipped: {w}"); }
    let scanner = SessionScanner::default();
    let want: Option<Stage> = match args.flag("stage") {
        Some(s) => Some(serde_json::from_value(serde_json::Value::String(s.to_owned())).context("stage must be now, blocked, ideas or shelf")?),
        None => None,
    };
    let rows: Vec<(Stage, &Project)> = projects
        .iter()
        .filter(|p| !p.archived)
        .map(|p| (stage_of(p, &scanner), p))
        .filter(|(s, _)| want.is_none_or(|w| w == *s))
        .collect();
    if args.has("json") {
        let v: Vec<serde_json::Value> = rows
            .iter()
            .map(|(s, p)| serde_json::json!({ "stage": s, "id": p.id, "title": p.title, "domain": p.domain, "next": p.next, "waitingOn": p.waiting_on }))
            .collect();
        println!("{}", serde_json::to_string_pretty(&v)?);
        return Ok(());
    }
    for stage in Stage::ALL {
        let here: Vec<_> = rows.iter().filter(|(s, _)| *s == stage).collect();
        if here.is_empty() { continue; }
        println!("{}", stage.as_str().to_uppercase());
        for (_, p) in here {
            let detail = match stage {
                Stage::Blocked => p.waiting_on.clone().map(|w| format!("on: {w}")),
                Stage::Shelf => p.shelved_at.map(|d| d.to_string()),
                _ => p.next.clone(),
            };
            println!("  {:<22} {:<12} {}", p.id, p.domain.as_str(), detail.unwrap_or_default());
        }
        println!();
    }
    Ok(())
}

fn show(id: &str, store: &Store) -> Result<()> {
    let p = store.load(id)?.ok_or_else(|| anyhow!("no project `{id}`"))?;
    let scanner = SessionScanner::default();
    let stage = stage_of(&p, &scanner);
    println!("{}", ow_core::sigil::ascii(&sigil(&p.id, p.domain), p.progress(None)));
    println!("\n{}  ·  {}  ·  {}", p.title.to_uppercase(), p.domain.as_str(), stage.as_str());
    if let Some(n) = &p.next { println!("next: {n}"); }
    if let Some(w) = &p.waiting_on { println!("waiting on: {w}"); }
    if let Some(lp) = &p.local_path {
        println!("path: {lp}");
        for s in scanner.sessions_for(lp, &ow_core::sessions::running_claudes()).iter().take(3) {
            println!("  {} {} {}", if s.running { "●" } else { " " }, s.last_at.format("%b %d %H:%M"), s.title.clone().unwrap_or_default());
        }
    }
    if let Some(d) = &p.description { println!("\n{d}"); }
    if let Some(r) = p.local_path.as_deref().and_then(repo::inspect) {
        println!("repo: {} · {} commits · {}", r.branch.unwrap_or_default(), r.commits, r.last_commit.unwrap_or_default());
    }
    if !p.decisions.is_empty() { println!("decisions:"); for d in &p.decisions { println!("  {} {} ({})", d.date, d.text, d.by); } }
    Ok(())
}

fn paste(args: &Args, store: &Store, config: &Config) -> Result<()> {
    let text = match args.positional.get(1) {
        Some(file) => std::fs::read_to_string(file).with_context(|| format!("reading {file}"))?,
        None => {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s)?;
            s
        }
    };
    let env = Envelope::parse(&text)?;
    let existing = store.load(&env.id()?)?;
    let preview = ow_core::preview_envelope(existing.as_ref(), &env, &config.user, "cli")?;
    println!("{} {}", if preview.creates { "create" } else { "update" }, preview.id);
    for c in &preview.changes {
        println!("  {:<12} {} → {}", c.field, c.before.clone().unwrap_or_else(|| "—".into()), c.after.clone().unwrap_or_else(|| "—".into()));
    }
    if args.has("dry-run") {
        return Ok(());
    }
    store.save(&preview.project)?;
    let summary = preview.changes.iter().map(|c| c.field.clone()).collect::<Vec<_>>().join(", ");
    report(store.sync(&format!("{}: {}", preview.id, if summary.is_empty() { "created".into() } else { summary })));
    Ok(())
}

fn edit(id: &str, store: &Store, config: &Config, verb: &str, f: impl FnOnce(&mut Project)) -> Result<()> {
    let mut p = store.load(id)?.ok_or_else(|| anyhow!("no project `{id}`"))?;
    f(&mut p);
    p.touched = Some(ow_core::Touch { at: Utc::now(), by: config.user.clone(), via: "cli".into() });
    store.save(&p)?;
    report(store.sync(&format!("{id}: {verb}")));
    Ok(())
}

fn report(r: ow_core::SyncReport) {
    if let Some(m) = r.committed { println!("committed: {m}"); }
    if r.pushed { println!("pushed"); }
    for w in r.warnings { eprintln!("warning: {w}"); }
}
