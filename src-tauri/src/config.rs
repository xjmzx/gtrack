// Where to look, and how to group what is found.
//
// gtrack never writes to a repository. This file is the only state it owns,
// and it holds nothing but paths and labels — there is no cache of scan
// results, deliberately: a stale cache of repo state is exactly the kind of
// confident wrong answer this tool exists to prevent.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// A named grouping of repositories, matched by directory name. Anything not
/// claimed by a group falls back to the name of the root it was found under,
/// so a new checkout shows up somewhere sensible without configuration.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Group {
    pub label: String,
    pub repos: Vec<String>,
}

/// A directory whose immediate children are checkouts.
///
/// The label is kept explicit even though the default roots now agree across
/// machines: a root is free-form, and a path someone adds by hand is as likely
/// to be named for where it sits on disk as for what it holds. A heading that
/// reads as a checkout path is not a heading — it is noise.
#[derive(Serialize, Clone, Debug, Deserialize)]
#[serde(from = "RootRepr")]
pub struct Root {
    /// `~` is expanded.
    pub path: String,
    /// Heading for repos in this root that no named group claims. Falls back
    /// to the directory name when absent.
    pub label: Option<String>,
    /// This folder holds copies whose push is a publication: nostr mirrors of
    /// projects developed elsewhere. Where they sit is the whole rule. Every
    /// repo here files under this root's heading, whatever its name, and is
    /// `no push`, so a new mirror needs no entry in any list.
    pub mirror: bool,
}

/// Accepts either a bare path string — the shape before labels existed — or a
/// full object. A config written by an older install must keep working, and
/// silently resetting someone's roots would be worse than either.
#[derive(Deserialize)]
#[serde(untagged)]
enum RootRepr {
    Bare(String),
    Full {
        path: String,
        #[serde(default)]
        label: Option<String>,
        #[serde(default)]
        mirror: bool,
    },
}

impl From<RootRepr> for Root {
    fn from(r: RootRepr) -> Self {
        match r {
            RootRepr::Bare(path) => Root { path, label: None, mirror: false },
            RootRepr::Full { path, label, mirror } => Root { path, label, mirror },
        }
    }
}

impl Root {
    /// The heading to file unclaimed repos under.
    pub fn heading(&self) -> String {
        self.label.clone().unwrap_or_else(|| {
            expand(&self.path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("?")
                .to_string()
        })
    }
}

/// A repository deleted on purpose, and what it was.
///
/// The only thing gtrack describes that it cannot scan. Every other row is a
/// measurement of something on disk; this is a note about something that is
/// deliberately not, and it exists because deletion alone does not answer the
/// question that made this tool — a dead end removed is cheaper to store but
/// no easier to identify six months later, when its name still appears in a
/// deploy note with nothing behind it.
///
/// Held here rather than in a file of its own because it is the same kind of
/// thing as `archived`: a decision that no local evidence could reveal. The
/// difference is only that one names a tree kept and the other a tree gone.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Tombstone {
    /// The directory name it had, which is what a stale reference will say.
    pub name: String,
    /// ISO date the tree was removed. Optional: a tombstone written from
    /// memory is worth more than none, and refusing it would mean the
    /// backlog of already-deleted repos could never be recorded at all.
    #[serde(default)]
    pub removed: Option<String>,
    /// What it was, and where anything worth keeping survives. The whole
    /// value of the entry is in this line.
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    #[serde(default = "default_roots")]
    pub roots: Vec<Root>,
    #[serde(default = "default_groups")]
    pub groups: Vec<Group>,
    /// Repositories retired on purpose, by name.
    ///
    /// A repo with no remote at all is *derived* to be an archive — the
    /// evidence is on disk. This list is the other half: a repo whose remote
    /// still exists but has been retired, which no local evidence can show.
    /// GitHub's own archived flag is the authority, and asking it would mean
    /// a network call per repository on every scan for a fact that changes
    /// perhaps twice a year. Declaring it is cheaper, instant, offline, and
    /// says the true thing — that this is a decision, not a measurement.
    #[serde(default)]
    pub archived: Vec<String>,
    /// Repositories deleted on purpose, kept as notes rather than trees.
    ///
    /// Nothing here is ever scanned — by construction, the tree is gone. A
    /// name that turns up on disk anyway is a contradiction worth showing
    /// rather than resolving silently: either it was re-cloned, or the
    /// tombstone was written before the deletion happened.
    #[serde(default)]
    pub retired: Vec<Tombstone>,
    /// Repositories that must not be pushed, by name.
    ///
    /// The third declared decision, beside `archived` and `retired`, and like
    /// them it describes an intent no amount of reading the disk could
    /// recover. A repo here is not broken and not finished — pushing it is
    /// simply an act to take deliberately rather than because a row said
    /// `1 unpushed` and the eye read that as a chore.
    ///
    /// The case it was built for: a `nostr://` remote. A push there is not a
    /// transfer, it is a signature — the commit is wrapped in an event signed
    /// with `nostr.nsec` and published to relays, where it cannot be recalled.
    /// Nothing in the working tree distinguishes that from an ordinary push,
    /// so nothing in a scan could infer it, so it has to be said.
    #[serde(default)]
    pub no_push: Vec<String>,
    /// Other people's projects, cloned to follow rather than to work on.
    ///
    /// The upstream tab. Kept apart from `roots` on purpose: those are trees
    /// you push from, and every check on them — pinned accounts, unpushed
    /// work, version files — asks whether *your* work is safe. A clone kept
    /// only to track a project asks something else: is it still identical to
    /// its upstream, and how far behind is it. Mixing the two would bury your
    /// own repos under rows answering the other question.
    #[serde(default)]
    pub upstream: Upstream,
}

/// Where the tracked clones live, and when one counts as gone quiet.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Upstream {
    /// Folders whose subfolders are categories, whose subfolders are clones —
    /// `~/code/bitcoin/lnd`. A clone directly under a root, or one folder
    /// deeper inside a category (`~/code/bitcoin/blockstream/Jade`), is found
    /// too. A root that does not exist is skipped silently, as with `roots`.
    #[serde(default = "default_upstream_roots")]
    pub roots: Vec<String>,
    /// Days since the upstream's newest commit after which a project reads as
    /// inactive. A state, not a fault: a finished project is not broken.
    #[serde(default = "default_inactive_days")]
    pub inactive_days: u32,
}

fn default_upstream_roots() -> Vec<String> {
    // The same relative path on every machine, as with `default_roots`.
    vec!["~/code".into()]
}

fn default_inactive_days() -> u32 {
    365
}

impl Default for Upstream {
    fn default() -> Self {
        Self { roots: default_upstream_roots(), inactive_days: default_inactive_days() }
    }
}

fn default_roots() -> Vec<Root> {
    // One root per GitHub identity, all three under `~/code_gh`, and the same
    // on every platform. The defaults used to carry a machine's own layout —
    // `~/code_upleb` and `~/code_vibe` beside the `~/code_gh` trees — which
    // meant a fresh install was right on exactly one box and quietly scanned
    // nothing on the others. Rooting everything at `~/code_gh` costs a symlink
    // at most and makes the built-in defaults true wherever they are read.
    //
    // The website trees are labelled by identity here rather than by domain:
    // the domains are groups now (below), because `adjmx` holds the fizx.uk
    // sites *and* the ledger apps, and a root heading cannot say both.
    //
    // `~/code_ngit` is the fourth identity, an npub rather than a GitHub
    // account, and the one default mirror root. Built in so that both machines
    // sort it alike with no config file.
    [
        ("~/code_gh/xjmzx", "xjmzx", false),
        ("~/code_gh/adjmx", "adjmx", false),
        ("~/code_gh/macos-node", "macos-node", false),
        ("~/code_ngit", "ngit", true),
    ]
    .into_iter()
    .map(|(path, label, mirror)| Root { path: path.into(), label: Some(label.into()), mirror })
    .collect()
}

fn default_groups() -> Vec<Group> {
    vec![
        Group {
            label: "n-suite".into(),
            repos: [
                "ndisc", "nchat", "nplay", "ntree", "nsmpl", "nping", "nview", "ncover", "nid",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        },
        Group {
            label: "ledger".into(),
            repos: ["nledger", "xledger", "vledger", "bledger", "aledger"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        // The website sets. They were root headings until the roots became
        // one-per-identity; as groups they say the true thing, which is that a
        // domain is a set of repositories and not a place on disk.
        Group {
            label: "jmzx.uk".into(),
            repos: ["jmzx.uk"].iter().map(|s| s.to_string()).collect(),
        },
        Group {
            label: "fizx.uk".into(),
            repos: [
                "fizx.uk",
                "relay.fizx.uk",
                "blst.fizx.uk",
                "fx.fizx.uk",
                "glmps.fizx.uk",
                "npub.fizx.uk",
                "pls.fizx.uk",
                "smpl.fizx.uk",
                "trth.fizx.uk",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        },
        Group {
            label: "upleb.uk".into(),
            repos: [
                "upleb.uk",
                "blst.upleb.uk",
                "fx.upleb.uk",
                "glmps.upleb.uk",
                "npub.upleb.uk",
                "pls.upleb.uk",
                "smpl.upleb.uk",
                "trth.upleb.uk",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        },
    ]
}

impl Default for Config {
    fn default() -> Self {
        Self {
            roots: default_roots(),
            groups: default_groups(),
            archived: Vec::new(),
            retired: Vec::new(),
            // Empty by default: a machine that has not said which repos must
            // not be pushed has not made the decision, and guessing one would
            // be inventing an intent.
            no_push: Vec::new(),
            upstream: Upstream::default(),
        }
    }
}

/// Whether an `archived` or `no_push` entry names this repository.
///
/// A bare entry (`ndisc`) names every repo of that name, in every root — the
/// original form, and still the right one for a name that occurs once. A
/// root-qualified entry (`ngit/ndisc`) names only the one under the root whose
/// heading is `ngit`. The qualified form exists because two roots can hold a
/// repo of the same name — a GitHub checkout and its nostr mirror — and a
/// decision as consequential as `no push` must land on the one it means.
/// Repo names never contain `/` (discovery is one level deep), so the split is
/// unambiguous. A qualifier naming no configured root matches nothing.
pub fn entry_names(entry: &str, root: &str, repo_name: &str) -> bool {
    match entry.split_once('/') {
        Some((r, n)) => r == root && n == repo_name,
        None => entry == repo_name,
    }
}

impl Config {
    /// Whether this repo has been declared retired. `root` is the heading of
    /// the root it was found under — see [`entry_names`].
    pub fn is_archived(&self, root: &str, repo_name: &str) -> bool {
        self.archived.iter().any(|a| entry_names(a, root, repo_name))
    }

    /// Whether pushing this repository has been declared off-limits.
    ///
    /// True of everything in a mirror root, and of whatever `no_push` names.
    pub fn is_no_push(&self, root: &str, repo_name: &str) -> bool {
        self.is_mirror_root(root) || self.no_push.iter().any(|n| entry_names(n, root, repo_name))
    }

    /// The tombstone for a name, if one was left. Used to mark the
    /// contradiction when a supposedly deleted tree is found on disk.
    pub fn tombstone(&self, repo_name: &str) -> Option<&Tombstone> {
        self.retired.iter().find(|t| t.name == repo_name)
    }

    /// Whether the root with this heading holds mirrors.
    pub(crate) fn is_mirror_root(&self, root: &str) -> bool {
        self.roots.iter().any(|r| r.mirror && r.heading() == root)
    }

    /// The heading a repo is listed under: its root's in a mirror root, else
    /// the named group that claims it, else its root's. The folder has to win
    /// for mirrors, because they share their names with the repos the groups
    /// are about.
    pub fn heading_for<'a>(&'a self, root: &'a str, repo_name: &str) -> &'a str {
        if self.is_mirror_root(root) {
            return root;
        }
        self.group_for(repo_name).unwrap_or(root)
    }

    /// Group label for a repo directory name, or `None` to fall back to its root.
    pub fn group_for(&self, repo_name: &str) -> Option<&str> {
        self.groups
            .iter()
            .find(|g| g.repos.iter().any(|r| r == repo_name))
            .map(|g| g.label.as_str())
    }
}

/// `~` is expanded here rather than at the edges so a config written by hand
/// behaves the same as one written by the app.
pub fn expand(p: &str) -> PathBuf {
    match p.strip_prefix("~/") {
        Some(rest) => match home() {
            Some(home) => home.join(rest),
            None => PathBuf::from(p),
        },
        None => PathBuf::from(p),
    }
}

/// The directory `~` stands for.
///
/// `HOME` is the Unix answer and leads there. Windows does not set it for a
/// process launched from Explorer, so a default config's roots would expand to
/// nothing and the window would come up empty; and where a POSIX shell like Git
/// Bash does set it, it holds a `/c/...` path that no Windows API can open.
/// `USERPROFILE` is the one that is both present and openable, so it leads there.
fn home() -> Option<PathBuf> {
    const KEYS: &[&str] = if cfg!(windows) { &["USERPROFILE", "HOME"] } else { &["HOME"] };
    KEYS.iter()
        .filter_map(std::env::var_os)
        .find(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// Where the installed app keeps its config, resolved without Tauri.
///
/// The app itself asks Tauri for this and that stays authoritative; this
/// mirrors the same rule so the headless scanner reads what the window reads.
/// A scanner that silently used built-in defaults while the app used a config
/// file would be a second tool wearing the first one's name — which it was,
/// until this existed.
pub fn platform_config_dir() -> Option<PathBuf> {
    const IDENT: &str = "uk.fizx.gtrack";
    let home = home()?;
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)?
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
    };
    Some(base.join(IDENT))
}

/// Debug builds keep their own config, per the suite convention, so a dev run
/// never rewrites the installed app's roots.
fn config_path(dir: &Path) -> PathBuf {
    dir.join(if cfg!(debug_assertions) {
        "gtrack.dev.json"
    } else {
        "gtrack.json"
    })
}

pub fn load(dir: &Path) -> Result<Config, String> {
    let path = config_path(dir);
    if !path.exists() {
        return Ok(Config::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("{} is malformed: {e}", path.display()))
}

pub fn save(dir: &Path, cfg: &Config) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    let path = config_path(dir);
    let body = serde_json::to_string_pretty(cfg).map_err(|e| format!("could not serialise: {e}"))?;
    fs::write(&path, body).map_err(|e| format!("could not write {}: {e}", path.display()))
}

/// Declare a repository archived, or take the declaration back.
///
/// The one write the window makes, and it touches only the `archived` list.
/// The file is edited as JSON rather than rewritten from `Config`, for two
/// reasons. A field the file leaves out falls back to its own default, and a
/// machine following the convention has no file at all — serialising the
/// whole struct would freeze today's defaults into it and quietly end that.
/// And the file is hand-edited: a key this version does not know about must
/// survive a toggle, and the keys keep their order (`preserve_order`).
///
/// A malformed file is refused, never repaired: the person editing it is
/// mid-thought, and a toggle that "fixed" it would destroy their edit. The
/// write goes to a temporary file first and is renamed over the original, so
/// a crash cannot leave half a config behind.
///
/// Archiving writes the bare name, unless another root holds a repo of the
/// same name (`shared`): a bare name claims them both, so archiving an old
/// `nping` would take the live one with it on the next scan. Un-archiving removes the
/// bare name *and* this root's qualified entry (`<root>/<name>`), so a row
/// archived by a hand-written qualified entry can still be toggled back.
pub fn set_archived(dir: &Path, root: &str, repo_name: &str, shared: bool, archived: bool) -> Result<(), String> {
    if repo_name.is_empty() || repo_name.contains(['/', '\\']) {
        return Err(format!("not a repository name: {repo_name:?}"));
    }
    let path = config_path(dir);
    let mut doc: serde_json::Value = if path.exists() {
        let raw = fs::read_to_string(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        serde_json::from_str(&raw).map_err(|e| format!("{} is malformed: {e}", path.display()))?
    } else {
        serde_json::Value::Object(Default::default())
    };
    let obj = doc
        .as_object_mut()
        .ok_or_else(|| format!("{} is not a JSON object", path.display()))?;
    let list = obj
        .entry("archived")
        .or_insert_with(|| serde_json::Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or_else(|| format!("`archived` in {} is not a list", path.display()))?;
    let names_it = |v: &serde_json::Value| v.as_str().is_some_and(|e| entry_names(e, root, repo_name));
    let present = list.iter().any(names_it);
    if archived == present {
        return Ok(());
    }
    if archived {
        list.push(serde_json::Value::String(if shared { format!("{root}/{repo_name}") } else { repo_name.into() }));
    } else {
        list.retain(|v| !names_it(v));
    }
    // Still has to parse as a config afterwards, or the next load fails and
    // the window comes up empty.
    serde_json::from_value::<Config>(doc.clone()).map_err(|e| format!("refusing to write an unreadable config: {e}"))?;

    fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    let body = serde_json::to_string_pretty(&doc).map_err(|e| format!("could not serialise: {e}"))? + "\n";
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, body).map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, &path).map_err(|e| format!("could not replace {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("gtrack-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn archiving_with_no_file_writes_only_the_list() {
        // The defaults must stay defaults: no roots or groups frozen in.
        let d = scratch("nofile");
        set_archived(&d, "xjmzx", "pong", false, true).unwrap();
        let raw = fs::read_to_string(config_path(&d)).unwrap();
        let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(v, serde_json::json!({ "archived": ["pong"] }));
        assert!(load(&d).unwrap().is_archived("xjmzx", "pong"));
        assert_eq!(load(&d).unwrap().roots.len(), Config::default().roots.len());
    }

    #[test]
    fn archiving_keeps_other_keys_and_their_order() {
        let d = scratch("keep");
        let before = r#"{"roots":["~/x"],"zzz_unknown":1,"archived":["LRNS"],"groups":[]}"#;
        fs::write(config_path(&d), before).unwrap();
        set_archived(&d, "xjmzx", "pong", false, true).unwrap();
        let raw = fs::read_to_string(config_path(&d)).unwrap();
        let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, ["roots", "zzz_unknown", "archived", "groups"]);
        assert_eq!(v["archived"], serde_json::json!(["LRNS", "pong"]));
    }

    #[test]
    fn unarchiving_removes_only_that_name_and_repeats_are_harmless() {
        let d = scratch("undo");
        fs::write(config_path(&d), r#"{"archived":["LRNS","pong"]}"#).unwrap();
        set_archived(&d, "xjmzx", "pong", false, false).unwrap();
        set_archived(&d, "xjmzx", "pong", false, false).unwrap();
        set_archived(&d, "xjmzx", "LRNS", false, true).unwrap();
        assert_eq!(load(&d).unwrap().archived, ["LRNS"]);
    }

    #[test]
    fn a_malformed_file_is_refused_not_repaired() {
        let d = scratch("bad");
        fs::write(config_path(&d), r#"{"archived": ["#).unwrap();
        assert!(set_archived(&d, "xjmzx", "pong", false, true).is_err());
        assert_eq!(fs::read_to_string(config_path(&d)).unwrap(), r#"{"archived": ["#);
    }

    #[test]
    fn a_path_is_not_a_repository_name() {
        let d = scratch("path");
        assert!(set_archived(&d, "xjmzx", "../etc", false, true).is_err());
        assert!(set_archived(&d, "xjmzx", "", false, true).is_err());
    }

    #[test]
    fn debug_builds_use_a_separate_config_file() {
        let p = config_path(Path::new("/tmp"));
        assert_eq!(p.file_name().unwrap(), "gtrack.dev.json");
    }

    #[test]
    fn groups_claim_their_repos_and_ignore_the_rest() {
        let c = Config::default();
        assert_eq!(c.group_for("nchat"), Some("n-suite"));
        assert_eq!(c.group_for("xledger"), Some("ledger"));
        assert_eq!(c.group_for("some-random-checkout"), None);
    }

    #[test]
    fn tilde_expands_from_home() {
        // Which variable carries it is the part that differs by platform.
        let (key, dir) = if cfg!(windows) {
            ("USERPROFILE", r"C:\home\test")
        } else {
            ("HOME", "/home/test")
        };
        std::env::set_var(key, dir);
        assert_eq!(expand("~/code"), PathBuf::from(dir).join("code"));
        assert_eq!(expand("/abs/path"), PathBuf::from("/abs/path"));
    }

    #[test]
    fn a_bare_string_root_still_parses() {
        // The shape written before labels existed.
        let cfg: Config = serde_json::from_str(r#"{"roots":["~/code_gh/xjmzx"],"groups":[]}"#).unwrap();
        assert_eq!(cfg.roots.len(), 1);
        assert_eq!(cfg.roots[0].path, "~/code_gh/xjmzx");
        assert_eq!(cfg.roots[0].label, None);
        // With no label it falls back to the directory name.
        assert_eq!(cfg.roots[0].heading(), "xjmzx");
    }

    #[test]
    fn a_labelled_root_uses_its_label() {
        let cfg: Config =
            serde_json::from_str(r#"{"roots":[{"path":"~/code_upleb","label":"upleb.uk"}],"groups":[]}"#).unwrap();
        assert_eq!(cfg.roots[0].heading(), "upleb.uk");
    }

    #[test]
    fn default_roots_are_code_gh_plus_one_mirror_folder() {
        // The point of the convention: the built-in defaults are true on any
        // machine that follows it, so a fresh install scans something.
        let (mirrors, own): (Vec<_>, Vec<_>) = Config::default().roots.into_iter().partition(|r| r.mirror);
        for r in own {
            assert!(
                r.path.starts_with("~/code_gh/"),
                "default root {} is outside ~/code_gh",
                r.path
            );
        }
        assert_eq!(mirrors.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["~/code_ngit"]);
    }

    #[test]
    fn in_a_mirror_root_the_folder_decides() {
        let c = Config::default();
        // The same name in two places: the group claims only the checkout.
        assert_eq!(c.heading_for("xjmzx", "ndisc"), "n-suite");
        assert_eq!(c.heading_for("ngit", "ndisc"), "ngit");
        assert_eq!(c.heading_for("macos-node", "nid"), "n-suite");
        assert_eq!(c.heading_for("ngit", "nid"), "ngit");
        assert_eq!(c.heading_for("xjmzx", "unclaimed"), "xjmzx");
        // No push comes with the folder, for names nobody has listed too.
        assert!(c.is_no_push("ngit", "ndisc"));
        assert!(c.is_no_push("ngit", "added-tomorrow"));
        assert!(!c.is_no_push("xjmzx", "ndisc"));
    }

    #[test]
    fn a_root_is_a_mirror_only_when_it_says_so() {
        let cfg: Config = serde_json::from_str(
            r#"{"roots":["~/a",{"path":"~/b","label":"b"},{"path":"~/c","mirror":true}]}"#,
        )
        .unwrap();
        assert_eq!(cfg.roots.iter().map(|r| r.mirror).collect::<Vec<_>>(), [false, false, true]);
        assert_eq!(cfg.heading_for("b", "ndisc"), "n-suite");
        assert_eq!(cfg.heading_for("c", "ndisc"), "c");
    }

    #[test]
    fn defaults_group_the_website_trees_by_domain() {
        // They were root headings once; a root now names an identity, and the
        // domains are the groups inside it.
        let c = Config::default();
        assert_eq!(c.group_for("relay.fizx.uk"), Some("fizx.uk"));
        assert_eq!(c.group_for("blst.upleb.uk"), Some("upleb.uk"));
        assert_eq!(c.group_for("jmzx.uk"), Some("jmzx.uk"));
    }

    #[test]
    fn a_repo_is_only_no_push_when_it_was_declared_one() {
        let cfg: Config = serde_json::from_str(r#"{"no_push":["ngit-cli-mirror"]}"#).unwrap();
        assert!(cfg.is_no_push("xjmzx", "ngit-cli-mirror"));
        // Not a prefix or substring match: `ngit-cli` is a different repo, and
        // a decision this consequential must land on the name it names.
        assert!(!cfg.is_no_push("xjmzx", "ngit-cli"));
        assert!(!cfg.is_no_push("xjmzx", "gtrack"));
        // Absent from the file is a machine that never made the decision, not
        // one that decided everything is pushable-with-care.
        assert!(Config::default().no_push.is_empty());
        assert!(!Config::default().is_no_push("xjmzx", "ngit-cli-mirror"));
    }

    #[test]
    fn a_qualified_entry_names_one_root_and_a_bare_one_names_all() {
        let cfg: Config =
            serde_json::from_str(r#"{"roots":[],"no_push":["ngit/ndisc","nips"],"archived":["adjmx/mdviewer"]}"#).unwrap();
        // The case it exists for: the nostr mirror is no-push, the GitHub
        // checkout of the same name is not.
        assert!(cfg.is_no_push("ngit", "ndisc"));
        assert!(!cfg.is_no_push("xjmzx", "ndisc"));
        // A bare entry still means every root, as it always did.
        assert!(cfg.is_no_push("ngit", "nips"));
        assert!(cfg.is_no_push("xjmzx", "nips"));
        // Exact on both halves: no prefix match on root or name.
        assert!(!cfg.is_no_push("ngi", "ndisc"));
        assert!(!cfg.is_no_push("ngit", "ndisc-mirror"));
        assert!(!cfg.is_no_push("ngit", "ngit/ndisc"));
        // The same rule for `archived`.
        assert!(cfg.is_archived("adjmx", "mdviewer"));
        assert!(!cfg.is_archived("macos-node", "mdviewer"));
    }

    #[test]
    fn unarchiving_clears_this_roots_qualified_entry_but_no_other() {
        let d = scratch("qualified");
        fs::write(config_path(&d), r#"{"archived":["ngit/ndisc","xjmzx/ndisc"]}"#).unwrap();
        set_archived(&d, "ngit", "ndisc", false, false).unwrap();
        let c = load(&d).unwrap();
        assert!(!c.is_archived("ngit", "ndisc"));
        assert!(c.is_archived("xjmzx", "ndisc"));
        assert_eq!(c.archived, vec!["xjmzx/ndisc".to_string()]);
        // Already archived through the qualified entry: no duplicate written.
        set_archived(&d, "xjmzx", "ndisc", false, true).unwrap();
        assert_eq!(load(&d).unwrap().archived, vec!["xjmzx/ndisc".to_string()]);
    }

    #[test]
    fn archiving_a_shared_name_leaves_its_namesake_alone() {
        let d = scratch("shared");
        set_archived(&d, "macos-node", "nping", true, true).unwrap();
        let c = load(&d).unwrap();
        assert!(c.is_archived("macos-node", "nping"));
        assert!(!c.is_archived("xjmzx", "nping"));
        set_archived(&d, "macos-node", "nping", true, false).unwrap();
        assert!(load(&d).unwrap().archived.is_empty());
    }

    #[test]
    fn a_declared_archive_is_recognised_by_name() {
        let mut c = Config::default();
        assert!(!c.is_archived("xjmzx", "LRCVZX"));
        c.archived.push("LRCVZX".into());
        assert!(c.is_archived("xjmzx", "LRCVZX"));
        assert!(!c.is_archived("xjmzx", "LRNS"));
    }

    #[test]
    fn a_config_without_the_field_still_parses() {
        // Every config written before `archived` and `retired` existed.
        let c: Config = serde_json::from_str(r#"{"roots":[],"groups":[]}"#).unwrap();
        assert!(c.archived.is_empty());
        assert!(c.retired.is_empty());
    }

    #[test]
    fn the_upstream_section_defaults_field_by_field() {
        // Absent entirely: every config written before the upstream tab.
        let c: Config = serde_json::from_str(r#"{"roots":[],"groups":[]}"#).unwrap();
        assert_eq!(c.upstream.roots, ["~/code"]);
        assert_eq!(c.upstream.inactive_days, 365);
        // Present but partial: the missing field keeps its own default.
        let c: Config = serde_json::from_str(r#"{"upstream":{"inactive_days":90}}"#).unwrap();
        assert_eq!(c.upstream.roots, ["~/code"]);
        assert_eq!(c.upstream.inactive_days, 90);
    }

    #[test]
    fn a_tombstone_needs_only_a_name() {
        // A repo deleted before this field existed can still be recorded from
        // memory; demanding a date would mean the backlog stays unwritten.
        let c: Config =
            serde_json::from_str(r#"{"roots":[],"groups":[],"retired":[{"name":"sonic.fizx.uk"}]}"#).unwrap();
        assert_eq!(c.retired.len(), 1);
        assert_eq!(c.retired[0].removed, None);
        assert_eq!(c.retired[0].note, None);
        assert!(c.tombstone("sonic.fizx.uk").is_some());
        assert!(c.tombstone("gtrack").is_none());
    }

    #[test]
    fn a_full_tombstone_round_trips() {
        let mut c = Config::default();
        c.retired.push(Tombstone {
            name: "svelte-static".into(),
            removed: Some("2026-08-27".into()),
            note: Some("Scaffold; nothing unique.".into()),
        });
        let back: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back.retired[0].name, "svelte-static");
        assert_eq!(back.retired[0].removed.as_deref(), Some("2026-08-27"));
    }
}
