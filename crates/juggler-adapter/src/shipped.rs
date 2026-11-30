//! AJ-E3706 (the D-106 pass, `docs/research/home-feed/git-and-pr-sources.md`):
//! what an agent shipped, as its tool's own records say it: a commit it
//! made (a `git commit` that succeeded, its `[branch sha] subject` line)
//! or a pull request it opened (a `gh pr create` or `glab mr create`
//! that printed its link, or Claude Code's own `pr-link` line).
//!
//! Read only where the adapter declares
//! [`crate::excerpts::ExcerptSources::SHIPPED`], through one shared,
//! pure parser (`juggler_adapters::common::shipped`); nothing here runs
//! git or `gh`, and nothing is fetched. A link is kept only in a shape
//! known to be a pull request's ([`PullRequest::from_url`]): `https`, on
//! a host by name, its path a GitHub, GitLab or Bitbucket pull request's.

use serde::{Deserialize, Serialize};

/// The most characters of a commit's subject or a pull request's title kept.
pub const SUBJECT_MAX: usize = 200;

/// A commit the agent made.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Commit {
    /// The branch it went on; `None` on a detached head.
    pub branch: Option<String>,
    /// Its short id, as git printed it (7 to 40 hex digits).
    pub sha: String,
    /// Its subject line (at most [`SUBJECT_MAX`] characters).
    pub subject: String,
    /// It amended the commit before it (`git commit --amend`).
    pub amended: bool,
}

/// A pull request (a GitLab merge request) the agent opened.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PullRequest {
    /// The host, lower case (`github.com`, an Enterprise host, `gitlab.com`).
    pub host: String,
    /// The repository's path on it (`owner/repo`, `group/sub/repo`).
    pub repo: String,
    /// Its number.
    pub number: u64,
    /// Its link (`https`, no query or fragment).
    pub url: String,
    /// Its title, when the command that opened it gave one (`--title`).
    pub title: Option<String>,
}

impl PullRequest {
    /// The pull request a link names, when it is one: `https`, a host by
    /// name (no user, no port other than none), its path
    /// `<repo>/pull/<n>` (GitHub and Enterprise), `<repo>/-/merge_requests/<n>`
    /// (GitLab) or `<repo>/pull-requests/<n>` (Bitbucket), with a query or
    /// fragment dropped. Anything else is no pull request: never guessed.
    #[must_use]
    pub fn from_url(url: &str) -> Option<Self> {
        let rest = url.trim().strip_prefix("https://")?;
        let rest = rest.split(['?', '#']).next()?;
        let (host, path) = rest.split_once('/')?;
        let host_ok = !host.is_empty()
            && host.len() <= 253
            && host.contains('.')
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.'));
        if !host_ok {
            return None;
        }
        let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
        let plain = |part: &str| {
            !part.is_empty()
                && part.len() <= 100
                && !part.starts_with('.')
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        };
        let (repo_parts, number): (&[&str], &str) = match parts.as_slice() {
            [repo @ .., "-", "merge_requests", n] if repo.len() >= 2 => (repo, n),
            [_, _, "pull" | "pull-requests", n] => (&parts[..2], n),
            _ => return None,
        };
        if !repo_parts.iter().all(|part| plain(part)) {
            return None;
        }
        if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) || number.len() > 9 {
            return None;
        }
        let number: u64 = number.parse().ok().filter(|n| *n > 0)?;
        let host = host.to_ascii_lowercase();
        let repo = repo_parts.join("/");
        let kind = &parts[repo_parts.len()..parts.len() - 1].join("/");
        Some(Self {
            url: format!("https://{host}/{repo}/{kind}/{number}"),
            host,
            repo,
            number,
            title: None,
        })
    }

    /// One key per pull request: `{host}/{repo}#{n}`.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}/{}#{}", self.host, self.repo, self.number)
    }
}

/// A pull request's state, as a record keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrState {
    /// Open.
    Open,
    /// Merged.
    Merged,
    /// Closed without a merge.
    Closed,
}

impl PrState {
    /// Its word (`open`, `merged`, `closed`).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Merged => "merged",
            Self::Closed => "closed",
        }
    }
}

/// A pull request a desktop app's record of a session keeps (the Claude
/// app's `prs[]`), with its state as the app keeps it current. The record
/// keeps no time for it: a change of state is told when it is seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordPr {
    /// The pull request.
    pub pr: PullRequest,
    /// Its state now.
    pub state: PrState,
    /// The app fixes its failing checks (its Auto-fix).
    pub auto_fix: bool,
}

/// Something an agent shipped.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Shipped {
    /// A commit it made.
    Commit(Commit),
    /// A pull request it opened.
    PullRequest(PullRequest),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pull_request_link_is_read_in_its_known_shapes_only() {
        let pr = PullRequest::from_url("https://github.com/acme/web-app/pull/142").unwrap();
        assert_eq!(
            (pr.host.as_str(), pr.repo.as_str(), pr.number),
            ("github.com", "acme/web-app", 142)
        );
        assert_eq!(pr.key(), "github.com/acme/web-app#142");
        let enterprise =
            PullRequest::from_url("https://git.Example.org/team/tool/pull/7?w=1#top").unwrap();
        assert_eq!(enterprise.url, "https://git.example.org/team/tool/pull/7");
        let gitlab =
            PullRequest::from_url("https://gitlab.com/group/sub/repo/-/merge_requests/5").unwrap();
        assert_eq!(gitlab.repo, "group/sub/repo");
        assert_eq!(
            gitlab.url,
            "https://gitlab.com/group/sub/repo/-/merge_requests/5"
        );
        let bitbucket =
            PullRequest::from_url("https://bitbucket.org/team/repo/pull-requests/9").unwrap();
        assert_eq!(bitbucket.number, 9);
        for not in [
            "http://github.com/acme/web-app/pull/142",
            "https://github.com/acme/web-app/issues/142",
            "https://github.com/acme/web-app/pull/abc",
            "https://github.com/acme/web-app/pull/0",
            "https://user@github.com/acme/web-app/pull/1",
            "https://github.com:8443/acme/web-app/pull/1",
            "https://localhost/acme/web-app/pull/1",
            "https://github.com/acme/../pull/1",
            "https://github.com/a/b/c/pull/1",
            "javascript:alert(1)//github.com/a/b/pull/1",
        ] {
            assert_eq!(PullRequest::from_url(not), None, "{not}");
        }
    }
}
