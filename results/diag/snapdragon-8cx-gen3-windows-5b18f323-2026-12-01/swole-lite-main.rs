//! Minimal Windows-capable stand-in for `swole bench`: drives a swole-harness bench executable
//! through its SWOLE_BENCH / SWOLE_TIME stdin/stdout protocol (same calibration + sampling rules as
//! cargo-swole's bench.rs: double iterations from 1 until a sample's timed part >= 1 ms (or wall >= 50 ms),
//! then >= 10 samples and >= 1 s of samples; report the median ns/call).
//!
//! usage: swole-lite list <exe>...            -> prints "<exe-file-stem>\t<name>" for each benchmark
//!        swole-lite time <out.jsonl> <regex-less substring filter or -> <exe>...
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn list(exe: &str) -> Vec<String> {
    let out = Command::new(exe).arg("--bench").output().expect("spawn");
    let s = String::from_utf8_lossy(&out.stdout);
    let mut v: Vec<String> = s.lines().filter_map(|l| l.strip_prefix("swole ran ").map(|n| n.to_string())).collect();
    if !out.status.success() {
        eprintln!("list: {exe} exited {:?}: {}", out.status.code(), String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or(""));
    }
    v.sort();
    v
}

struct Proc { child: std::process::Child, stdin: std::process::ChildStdin, out: BufReader<std::process::ChildStdout>, throughput: Option<(String, u64)> }

impl Proc {
    fn start(exe: &str, name: &str) -> Proc {
        let mut child = Command::new(exe).arg("--bench").env("SWOLE_BENCH", name).env("SWOLE_TIME", "1")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("spawn");
        let stdin = child.stdin.take().unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        Proc { child, stdin, out, throughput: None }
    }
    /// returns (nanos of timed part, wall)
    fn sample(&mut self, iters: u64) -> Result<(u64, Duration), String> {
        let t = Instant::now();
        writeln!(self.stdin, "{iters}").and_then(|_| self.stdin.flush()).map_err(|e| format!("write: {e}"))?;
        loop {
            let mut line = String::new();
            let n = self.out.read_line(&mut line).map_err(|e| e.to_string())?;
            if n == 0 { return Err("benchmark process exited".into()); }
            let line = line.trim_end();
            if let Some(r) = line.strip_prefix("swole sample ") {
                return Ok((r.parse().map_err(|e| format!("{e}"))?, t.elapsed()));
            }
            if let Some(r) = line.strip_prefix("swole throughput ") {
                let mut it = r.split(' ');
                let unit = it.next().unwrap().to_string();
                let amt: u64 = it.next().unwrap().parse().unwrap_or(0);
                self.throughput = Some((unit, amt));
            }
        }
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

fn time_one(exe: &str, name: &str) -> Result<String, String> {
    let mut p = Proc::start(exe, name);
    let mut iters = 1u64;
    loop {
        let (nanos, wall) = p.sample(iters)?;
        if Duration::from_nanos(nanos) >= Duration::from_millis(1) || wall >= Duration::from_millis(50) { break; }
        if iters >= 1 << 40 { return Err("does nothing the clock sees".into()); }
        iters *= 2;
    }
    let mut spent = Duration::ZERO;
    let mut per: Vec<f64> = vec![];
    while per.len() < 10 || spent < Duration::from_secs(1) {
        let (nanos, wall) = p.sample(iters)?;
        spent += wall;
        per.push(nanos as f64 / iters as f64);
    }
    drop(p.stdin);
    let _ = p.child.wait();
    let med = median(per.clone());
    let min = per.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = per.iter().cloned().fold(0.0, f64::max);
    let tp = match &p.throughput {
        Some((unit, amt)) if *amt > 0 => format!(",\"throughput_unit\":\"{unit}/s\",\"throughput\":{:.1}", *amt as f64 / (med * 1e-9)),
        _ => String::new(),
    };
    Ok(format!("{{\"bench\":\"{}\",\"name\":\"{}\",\"ns\":{:.3},\"min_ns\":{:.3},\"max_ns\":{:.3},\"samples\":{},\"iterations\":{}{}}}",
        std::path::Path::new(exe).file_stem().unwrap().to_string_lossy().split('-').next().unwrap(),
        name.replace('\\', "\\\\").replace('"', "\\\""), med, min, max, per.len(), iters, tp))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("list") => {
            for exe in &args[1..] { for n in list(exe) { println!("{}\t{}", exe, n); } }
        }
        Some("time") => {
            // time <out.jsonl> <exe> <names-file or ->  : names-file lines are benchmark names; "-" = all
            let out_path = &args[1];
            let exe = &args[2];
            let names: Vec<String> = if args[3] == "-" { list(exe) } else {
                std::fs::read_to_string(&args[3]).unwrap().lines().map(String::from).filter(|l| !l.is_empty()).collect()
            };
            let mut out = std::fs::OpenOptions::new().create(true).append(true).open(out_path).unwrap();
            let total = names.len();
            for (i, n) in names.iter().enumerate() {
                match time_one(exe, n) {
                    Ok(j) => { writeln!(out, "{j}").unwrap(); eprintln!("[{}/{}] {n}", i + 1, total); }
                    Err(e) => { writeln!(out, "{{\"bench\":\"{}\",\"name\":\"{}\",\"error\":\"{}\"}}", exe, n.replace('"', "'"), e.replace('"', "'")).unwrap(); eprintln!("[{}/{}] {n}: ERROR {e}", i + 1, total); }
                }
            }
        }
        _ => eprintln!("usage"),
    }
}
