//! Codeforces API access, caching and problem filtering.

use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const API_PROBLEMS: &str = "https://codeforces.com/api/problemset.problems";
const CACHE_TTL_SECS: u64 = 24 * 3600;

#[derive(Clone, Serialize, Deserialize)]
pub struct Problem {
    pub id: String,
    pub contest_id: u32,
    pub index: String,
    pub name: String,
    pub rating: u32,
    pub tags: Vec<String>,
    pub solved: u64,
}

impl Problem {
    pub fn url(&self) -> String {
        format!("https://codeforces.com/problemset/problem/{}/{}", self.contest_id, self.index)
    }
}

#[derive(Serialize, Deserialize)]
struct Cache {
    time: u64,
    problems: Vec<Problem>,
}

#[derive(Deserialize)]
struct ApiResp<T> {
    status: String,
    comment: Option<String>,
    result: Option<T>,
}

#[derive(Deserialize)]
struct ProblemsResult {
    problems: Vec<ApiProblem>,
    #[serde(rename = "problemStatistics")]
    problem_statistics: Vec<ApiStat>,
}

#[derive(Deserialize)]
struct ApiProblem {
    #[serde(rename = "contestId")]
    contest_id: Option<u32>,
    index: String,
    name: String,
    rating: Option<u32>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Deserialize)]
struct ApiStat {
    #[serde(rename = "contestId")]
    contest_id: Option<u32>,
    index: String,
    #[serde(rename = "solvedCount", default)]
    solved_count: u64,
}

#[derive(Deserialize)]
struct Submission {
    verdict: Option<String>,
    problem: SubProblem,
}

#[derive(Deserialize)]
struct SubProblem {
    #[serde(rename = "contestId")]
    contest_id: Option<u32>,
    index: String,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn cache_path() -> PathBuf {
    std::env::temp_dir().join("cf_topic_finder_cache.json")
}

fn get_json<T: serde::de::DeserializeOwned>(url: &str) -> Result<T, String> {
    ureq::get(url)
        .set("User-Agent", "cf-topic-finder-gui/0.1")
        .timeout(Duration::from_secs(30))
        .call()
        .map_err(|e| format!("Network error: {e}"))?
        .into_json::<T>()
        .map_err(|e| format!("Bad response from Codeforces: {e}"))
}

pub fn load_problems(refresh: bool) -> Result<Vec<Problem>, String> {
    if !refresh {
        if let Ok(s) = std::fs::read_to_string(cache_path()) {
            if let Ok(c) = serde_json::from_str::<Cache>(&s) {
                if now().saturating_sub(c.time) < CACHE_TTL_SECS {
                    return Ok(c.problems);
                }
            }
        }
    }
    let resp: ApiResp<ProblemsResult> = get_json(API_PROBLEMS)?;
    if resp.status != "OK" {
        return Err(format!("Codeforces API error: {}", resp.comment.unwrap_or_default()));
    }
    let result = resp.result.ok_or("Empty response from Codeforces")?;
    let stats: std::collections::HashMap<(u32, String), u64> = result
        .problem_statistics
        .into_iter()
        .filter_map(|s| s.contest_id.map(|c| ((c, s.index), s.solved_count)))
        .collect();
    let problems: Vec<Problem> = result
        .problems
        .into_iter()
        .filter_map(|p| {
            let (contest_id, rating) = (p.contest_id?, p.rating?);
            Some(Problem {
                id: format!("{}{}", contest_id, p.index),
                solved: stats.get(&(contest_id, p.index.clone())).copied().unwrap_or(0),
                contest_id,
                index: p.index,
                name: p.name,
                rating,
                tags: p.tags,
            })
        })
        .collect();
    let _ = serde_json::to_string(&Cache { time: now(), problems: problems.clone() })
        .map(|s| std::fs::write(cache_path(), s));
    Ok(problems)
}

/// IDs of problems the handle has already solved.
pub fn solved_by(handle: &str) -> Result<HashSet<String>, String> {
    let url = format!("https://codeforces.com/api/user.status?handle={}", handle.trim());
    let resp: ApiResp<Vec<Submission>> = get_json(&url)?;
    if resp.status != "OK" {
        return Err(format!("Handle '{}' not found", handle.trim()));
    }
    Ok(resp
        .result
        .unwrap_or_default()
        .into_iter()
        .filter(|s| s.verdict.as_deref() == Some("OK"))
        .filter_map(|s| s.problem.contest_id.map(|c| format!("{}{}", c, s.problem.index)))
        .collect())
}

pub struct Query {
    pub tags: Vec<String>,
    pub min: u32,
    pub max: u32,
    pub count: usize,
    pub handle: String,
    pub refresh: bool,
}

/// Returns (problems, optional warning).
pub fn search(q: &Query) -> Result<(Vec<Problem>, Option<String>), String> {
    let problems = load_problems(q.refresh)?;
    let mut warning = None;
    let done = if q.handle.trim().is_empty() {
        HashSet::new()
    } else {
        solved_by(&q.handle).unwrap_or_else(|e| {
            warning = Some(format!("{e}. Solved problems were not filtered."));
            HashSet::new()
        })
    };

    let mut pool: Vec<(usize, Problem)> = problems
        .into_iter()
        .filter(|p| p.rating >= q.min && p.rating <= q.max && !done.contains(&p.id))
        .filter_map(|p| {
            let m = q.tags.iter().filter(|t| p.tags.contains(t)).count();
            (m > 0).then(|| (m, p))
        })
        .collect();
    if pool.is_empty() {
        return Err("No matching problems. Widen the rating range or pick other tags.".into());
    }
    pool.shuffle(&mut rand::thread_rng());
    pool.sort_by(|a, b| b.0.cmp(&a.0)); // stable: more tag matches first, rest random
    let mut picked: Vec<Problem> = pool.into_iter().take(q.count).map(|(_, p)| p).collect();
    // Show easiest first; ties go to the problem more people have solved.
    picked.sort_by(|a, b| a.rating.cmp(&b.rating).then(b.solved.cmp(&a.solved)));
    Ok((picked, warning))
}
