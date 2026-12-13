use serde::Deserialize;
use std::{collections::HashMap, io::Read, time::Duration};

const LIMIT: u64 = 256_000;

#[derive(Clone, Debug)]
pub struct Plugin {
    pub repo: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub entrypoint: String,
    pub branch: String,
    pub models: Vec<String>,
    pub capabilities: Vec<String>,
    pub rating_issue: Option<u64>,
    pub github_stars: u64,
    pub rating: Option<f32>,
    pub rating_count: usize,
}

#[derive(Deserialize)]
struct Search {
    items: Vec<Repository>,
}

#[derive(Deserialize)]
struct Repository {
    full_name: String,
    default_branch: String,
    stargazers_count: u64,
}

#[derive(Deserialize)]
struct Manifest {
    schema_version: u32,
    name: String,
    description: String,
    version: String,
    entrypoint: String,
    models: Vec<String>,
    capabilities: Vec<String>,
    rating_issue: Option<u64>,
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    let connector = ureq::native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
    let agent = ureq::AgentBuilder::new()
        .tls_connector(std::sync::Arc::new(connector))
        .build();
    let response = agent
        .get(url)
        .set("User-Agent", "BandOS-desktop")
        .timeout(Duration::from_secs(12))
        .call()
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err("GitHub response is too large".into());
    }
    Ok(bytes)
}

fn json<T: serde::de::DeserializeOwned>(url: &str) -> Result<T, String> {
    serde_json::from_slice(&get(url)?).map_err(|e| e.to_string())
}

fn safe_entrypoint(value: &str) -> bool {
    value.ends_with(".rhai")
        && !value.starts_with('/')
        && value
            .split('/')
            .all(|part| part != ".." && !part.is_empty())
}

pub fn discover() -> Result<Vec<Plugin>, String> {
    let search: Search = json(
        "https://api.github.com/search/repositories?q=topic%3Abandos-plugin&sort=updated&per_page=20",
    )?;
    let mut plugins = Vec::new();
    for repo in search.items {
        if !repo.full_name.split('/').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        }) {
            continue;
        }
        let url = format!(
            "https://raw.githubusercontent.com/{}/{}/bandos-plugin.json",
            repo.full_name, repo.default_branch
        );
        let Ok(manifest) = json::<Manifest>(&url) else {
            continue;
        };
        if manifest.schema_version != 1 || !safe_entrypoint(&manifest.entrypoint) {
            continue;
        }
        let (rating, rating_count) =
            repo_ratings(&repo.full_name, manifest.rating_issue).unwrap_or((None, 0));
        plugins.push(Plugin {
            repo: repo.full_name,
            branch: repo.default_branch,
            name: manifest.name,
            description: manifest.description,
            version: manifest.version,
            entrypoint: manifest.entrypoint,
            models: manifest.models,
            capabilities: manifest.capabilities,
            rating_issue: manifest.rating_issue,
            github_stars: repo.stargazers_count,
            rating,
            rating_count,
        });
    }
    Ok(plugins)
}

#[derive(Deserialize)]
struct Comment {
    body: String,
    user: User,
}
#[derive(Deserialize)]
struct User {
    login: String,
}

fn repo_ratings(repo: &str, issue: Option<u64>) -> Result<(Option<f32>, usize), String> {
    let Some(issue) = issue else {
        return Ok((None, 0));
    };
    let comments: Vec<Comment> = json(&format!(
        "https://api.github.com/repos/{repo}/issues/{issue}/comments?per_page=100"
    ))?;
    Ok(aggregate_ratings(comments))
}

fn aggregate_ratings(comments: Vec<Comment>) -> (Option<f32>, usize) {
    let mut ratings = HashMap::new();
    for comment in comments {
        for line in comment.body.lines() {
            if let Some(value) = line.trim().strip_prefix("BandOS rating: ") {
                if let Some(number) = value.strip_suffix("/5").and_then(|n| n.parse::<u8>().ok()) {
                    if (1..=5).contains(&number) {
                        ratings.insert(comment.user.login.clone(), number);
                    }
                }
            }
        }
    }
    if ratings.is_empty() {
        return (None, 0);
    }
    let average = ratings.values().map(|v| *v as f32).sum::<f32>() / ratings.len() as f32;
    (Some(average), ratings.len())
}

pub fn download(plugin: &Plugin) -> Result<Vec<u8>, String> {
    get(&format!(
        "https://raw.githubusercontent.com/{}/{}/{}",
        plugin.repo, plugin.branch, plugin.entrypoint
    ))
}

pub fn rating_url(plugin: &Plugin) -> Option<String> {
    plugin
        .rating_issue
        .map(|issue| format!("https://github.com/{}/issues/{issue}", plugin.repo))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entrypoints_cannot_escape_plugin_file() {
        assert!(safe_entrypoint("main.rhai"));
        assert!(!safe_entrypoint("../main.rhai"));
        assert!(!safe_entrypoint("main.py"));
    }
    #[test]
    fn ratings_use_latest_valid_score_per_user() {
        let comments = vec![
            Comment {
                body: "BandOS rating: 1/5".into(),
                user: User { login: "a".into() },
            },
            Comment {
                body: "BandOS rating: 5/5".into(),
                user: User { login: "a".into() },
            },
            Comment {
                body: "BandOS rating: 3/5".into(),
                user: User { login: "b".into() },
            },
            Comment {
                body: "BandOS rating: 9/5".into(),
                user: User { login: "c".into() },
            },
        ];
        assert_eq!(aggregate_ratings(comments), (Some(4.0), 2));
    }
}
