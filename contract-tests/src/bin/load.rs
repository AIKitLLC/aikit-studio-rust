//! Fixed-rate load on the member list, to check the P1 targets (p95 <= 80 ms at 50 RPS).
//!
//! WHY fixed rate, not "as fast as possible": the P1 target is latency at a known load; an
//! open-loop rate keeps a slow server from hiding its own slowness by slowing the client.
//! Usage: RPS=50 SECONDS=30 BACKEND=new BASE_URL=.. DATABASE_URL=.. JWT_SECRET=.. cargo run --release --bin load
//! READ=tree loads GET .../tree on a 21-org tree (root, 4 teams, 4 groups each) instead;
//! READ=list loads GET /organizations?limit=20 for the owner of that tree (21 reachable orgs).

use std::time::{Duration, Instant};

use contract_tests::env::var;
use contract_tests::fixture::Fixture;
use contract_tests::token;

#[tokio::main]
async fn main() {
    let rps: u64 = std::env::var("RPS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50);
    let seconds: u64 = std::env::var("SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let base = var("BASE_URL");
    let secret = var("JWT_SECRET");

    let f = Fixture::from_env().await;
    let (owner, _) = f.user("LoadOwner").await;
    let org = f.org(None, owner).await;
    f.member(org, owner, "OWNER").await;
    for _ in 0..19 {
        let (u, _) = f.user("LoadMem").await;
        f.member(org, u, "MEMBER").await;
    }
    let mut url = format!("{base}/api/v1/organizations/{org}/members?limit=20");
    let read = std::env::var("READ").unwrap_or_default();
    if read == "tree" || read == "list" {
        for _ in 0..4 {
            let team = f.org(Some(org), owner).await;
            for _ in 0..4 {
                f.org(Some(team), owner).await;
            }
        }
        url = if read == "tree" {
            format!("{base}/api/v1/organizations/{org}/tree")
        } else {
            format!("{base}/api/v1/organizations?limit=20")
        };
    }
    let auth = format!("Bearer {}", token::session(&secret, owner));
    let http = reqwest::Client::new();

    let total = rps * seconds;
    let gap = Duration::from_nanos(1_000_000_000 / rps);
    let start = Instant::now();
    let mut tasks = Vec::with_capacity(total as usize);
    for i in 0..total {
        let due = start + gap * i as u32;
        tokio::time::sleep_until(due.into()).await;
        let (http, url, auth) = (http.clone(), url.clone(), auth.clone());
        tasks.push(tokio::spawn(async move {
            let t = Instant::now();
            let ok = http
                .get(&url)
                .header("authorization", auth)
                .send()
                .await
                .map(|r| r.status().as_u16() == 200)
                .unwrap_or(false);
            (t.elapsed(), ok)
        }));
    }
    let mut lat = Vec::with_capacity(tasks.len());
    let mut errors = 0;
    for t in tasks {
        let (d, ok) = t.await.unwrap();
        if !ok {
            errors += 1;
        }
        lat.push(d);
    }
    lat.sort();
    let pct =
        |p: f64| lat[((lat.len() as f64 * p) as usize).min(lat.len() - 1)].as_secs_f64() * 1000.0;
    println!(
        "requests={} rps={} errors={} p50={:.2}ms p95={:.2}ms p99={:.2}ms max={:.2}ms",
        lat.len(),
        rps,
        errors,
        pct(0.50),
        pct(0.95),
        pct(0.99),
        lat.last().unwrap().as_secs_f64() * 1000.0
    );
}
