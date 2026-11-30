//! Where the forges' REST APIs keep a project and its requests.

use super::super::{ProjectPath, PullRequestUrl};

/// `repos/owner/repo`
pub fn github_repo(project: &ProjectPath) -> String {
    format!("repos/{project}")
}

/// `projects/group%2Fproject`
pub fn gitlab_project(project: &ProjectPath) -> String {
    format!("projects/{}", project.as_str().replace('/', "%2F"))
}

/// `repos/owner/repo/pulls/12` or `projects/group%2Fproject/merge_requests/12`.
pub fn request(pr: &PullRequestUrl) -> String {
    match pr.forge() {
        super::super::Forge::GitHub => format!("{}/pulls/{}", github_repo(pr.project()), pr.number()),
        super::super::Forge::GitLab => format!("{}/merge_requests/{}", gitlab_project(pr.project()), pr.number()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_of_requests() {
        assert_eq!(request(&PullRequestUrl::parse("https://github.com/o/r/pull/3").unwrap()), "repos/o/r/pulls/3");
        assert_eq!(request(&PullRequestUrl::parse("https://gitlab.com/g/sub/p/-/merge_requests/4").unwrap()), "projects/g%2Fsub%2Fp/merge_requests/4");
    }
}
