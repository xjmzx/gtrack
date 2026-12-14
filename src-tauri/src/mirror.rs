//! Whether a grasp mirror is due a push.
//!
//! The suite's rule (ndisc `SUITE.md`): our own work is mirrored from GitHub to
//! grasp once per minor release, as that release's last step. Between releases
//! a mirror is meant to lag, so *behind its twin* is not worth saying. What is
//! worth saying is that a minor release exists which grasp does not have — and
//! neither checkout can say that alone, since each reads clean against its own
//! remote.
//!
//! Everything here is local: the twin is another checkout gtrack already scans,
//! and both sides are read as of their last fetch. No network, and nothing
//! written.

use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::scan::{git, RemoteKind, RepoStatus};

type Version = (u64, u64, u64);

/// `v0.8.0` or `0.8.0`, and nothing else. A prerelease is not a release line:
/// a beta goes to grasp when it is meant for other people, which is a decision
/// no tag records, so betas are left out rather than guessed at.
fn release(tag: &str) -> Option<Version> {
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.');
    let mut next = || parts.next().filter(|p| p.bytes().all(|b| b.is_ascii_digit()))?.parse().ok();
    let v = (next()?, next()?, next()?);
    parts.next().is_none().then_some(v)
}

/// The newest minor release line among `tags`: its newest version, and every
/// tag in it. Patches belong to their line, so 0.9.2 alone is still 0.9.
fn newest_line(tags: &str) -> Option<(Version, Vec<&str>)> {
    let all: Vec<(Version, &str)> =
        tags.lines().map(str::trim).filter_map(|t| release(t).map(|v| (v, t))).collect();
    let newest = all.iter().map(|(v, _)| *v).max()?;
    let line = all.iter().filter(|(v, _)| (v.0, v.1) == (newest.0, newest.1)).map(|(_, t)| *t).collect();
    Some((newest, line))
}

/// The version a mirror is due, or `None` when it has that release line.
///
/// Having it takes both halves. The commit, because that is the code; and the
/// tag, because a plain `git push` leaves tags behind and the release is then
/// there with nothing naming it — which is what happened to nplay 0.8.0. The
/// tag half needs the remote's own listing, so it is asked only when a fetch
/// just supplied one.
fn due(tags: &str, has_commit: impl Fn(&str) -> bool, listing: Option<&[String]>) -> Option<String> {
    let (v, line) = newest_line(tags)?;
    let on_grasp = line
        .iter()
        .any(|t| has_commit(t) && listing.is_none_or(|l| l.iter().any(|have| have == t)));
    (!on_grasp).then(|| format!("{}.{}.{}", v.0, v.1, v.2))
}

/// Fill in `due` on every nostr mirror that has a twin.
///
/// `repos` is everything the roots hold, with each one's root heading. The twin
/// is the same-named checkout outside the mirror roots that actually contains
/// the mirror's commit: two accounts here both have an `nping`, and only one of
/// them is the project being mirrored. With no such checkout — somebody else's
/// repo, or a twin that has not been fetched — nothing is claimed.
pub(crate) fn mark_due(cfg: &Config, repos: &[(PathBuf, String)], rows: &mut [RepoStatus]) {
    for row in rows.iter_mut().filter(|r| r.remote_kind == RemoteKind::Nostr && !r.declared_archive) {
        let path = PathBuf::from(&row.path);
        if !repos.iter().any(|(p, root)| *p == path && cfg.is_mirror_root(root)) {
            continue;
        }
        let Some(tip) = git(&path, &["rev-parse", "--verify", "--quiet", "@{u}^{commit}"]) else { continue };
        let twin = repos
            .iter()
            .filter(|(p, root)| p.file_name() == path.file_name() && !cfg.is_mirror_root(root))
            .map(|(p, _)| p.as_path())
            .find(|p| git(p, &["cat-file", "-e", &format!("{tip}^{{commit}}")]).is_some());
        if let Some(twin) = twin {
            row.due = due_against(twin, &tip, row.remote_tags.as_deref());
        }
    }
}

fn due_against(twin: &Path, tip: &str, listing: Option<&[String]>) -> Option<String> {
    // Tags GitHub's branch holds, not whatever is lying around locally: a tag
    // on an unpushed commit is not a release yet.
    let tags = git(twin, &["tag", "--merged", "@{u}"])?;
    due(&tags, |t| git(twin, &["merge-base", "--is-ancestor", &format!("refs/tags/{t}"), tip]).is_some(), listing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn only_plain_releases_count() {
        assert_eq!(release("v0.8.0"), Some((0, 8, 0)));
        assert_eq!(release("1.2.3"), Some((1, 2, 3)));
        for t in ["v0.1.0-beta.12", "v0.8", "v0.8.0.1", "nightly", "", "v..", "v0.+8.0"] {
            assert_eq!(release(t), None, "{t:?}");
        }
    }

    #[test]
    fn a_new_minor_is_due_and_a_patch_is_not() {
        let has = |have: &'static [&'static str]| move |t: &str| have.contains(&t);
        assert_eq!(due("v0.8.0\nv0.9.0", has(&["v0.8.0"]), None).as_deref(), Some("0.9.0"));
        // Numeric, not textual: 0.10 is newer than 0.9.
        assert_eq!(due("v0.10.0\nv0.9.0", has(&["v0.9.0"]), None).as_deref(), Some("0.10.0"));
        // A patch waits for the next minor.
        assert_eq!(due("v0.8.0\nv0.8.1", has(&["v0.8.0"]), None), None);
        // A line grasp has none of is due at its newest version.
        assert_eq!(due("v0.8.0\nv0.9.0\nv0.9.1", has(&["v0.8.0"]), None).as_deref(), Some("0.9.1"));
        assert_eq!(due("v0.9.0\nv1.0.0", has(&["v0.9.0"]), None).as_deref(), Some("1.0.0"));
    }

    #[test]
    fn nothing_released_is_nothing_due() {
        assert_eq!(due("", |_| false, None), None);
        assert_eq!(due("v0.1.0-beta.11\nv0.1.0-beta.12", |_| false, None), None);
    }

    #[test]
    fn a_release_whose_tag_never_arrived_is_still_due() {
        // nplay 0.8.0: `main` was pushed, the tag was not.
        let behind = list(&["v0.7.0"]);
        assert_eq!(due("v0.7.0\nv0.8.0", |_| true, Some(&behind)).as_deref(), Some("0.8.0"));
        let level = list(&["v0.7.0", "v0.8.0"]);
        assert_eq!(due("v0.7.0\nv0.8.0", |_| true, Some(&level)), None);
        // Not asked is not a missing tag.
        assert_eq!(due("v0.7.0\nv0.8.0", |_| true, None), None);
        // Any tag of the line will do.
        let patched = list(&["v0.8.1"]);
        assert_eq!(due("v0.8.0\nv0.8.1", |_| true, Some(&patched)), None);
    }

    #[test]
    fn the_twin_is_the_checkout_that_holds_the_mirrors_commit() {
        let base = std::env::temp_dir().join(format!("gtrack-mirror-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let run = |dir: &Path, args: &[&str]| {
            let ok = std::process::Command::new("git")
                .arg("-C").arg(dir)
                .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
                .args(args).output().unwrap();
            assert!(ok.status.success(), "{args:?}: {}", String::from_utf8_lossy(&ok.stderr));
        };
        for d in ["hub", "other/app", "mine", "ngit"] {
            std::fs::create_dir_all(base.join(d)).unwrap();
        }
        // A namesake with a history of its own, listed first on purpose.
        run(&base.join("other/app"), &["init", "-q", "-b", "main"]);
        run(&base.join("other/app"), &["commit", "-q", "--allow-empty", "-m", "unrelated"]);
        run(&base.join("other/app"), &["tag", "v9.0.0"]);
        let hub = base.join("hub");
        run(&hub, &["init", "-q", "-b", "main"]);
        run(&hub, &["commit", "-q", "--allow-empty", "-m", "one"]);
        run(&hub, &["tag", "v0.1.0"]);
        run(&base, &["clone", "-q", "hub", "ngit/app"]);
        run(&hub, &["commit", "-q", "--allow-empty", "-m", "two"]);
        run(&hub, &["tag", "v0.2.0"]);
        run(&base, &["clone", "-q", "hub", "mine/app"]);

        let cfg: Config = serde_json::from_value(serde_json::json!({
            "roots": [
                {"path": base.join("other"), "label": "other"},
                {"path": base.join("mine"), "label": "mine"},
                {"path": base.join("ngit"), "label": "ngit", "mirror": true},
            ], "groups": []
        })).unwrap();
        let mut rows = crate::scan::scan(&cfg, false);
        assert!(rows.iter().all(|r| r.due.is_none()), "a path remote is not a grasp mirror");
        for r in rows.iter_mut().filter(|r| r.group == "ngit") {
            r.remote_kind = RemoteKind::Nostr;
        }
        let repos = crate::scan::discover(&cfg);
        mark_due(&cfg, &repos, &mut rows);
        let due: Vec<_> = rows.iter().filter_map(|r| r.due.as_deref().map(|d| (r.group.as_str(), d))).collect();
        assert_eq!(due, [("ngit", "0.2.0")]);

        // Caught up: nothing due.
        run(&base.join("ngit/app"), &["pull", "-q", "--ff-only"]);
        rows.iter_mut().for_each(|r| r.due = None);
        mark_due(&cfg, &repos, &mut rows);
        assert!(rows.iter().all(|r| r.due.is_none()));
        let _ = std::fs::remove_dir_all(&base);
    }
}
