use std::process::Command;

struct Commit {
    hash: String,
    date: String,
    status: String,
    time: String,
    message: String,
}

fn main() {
    let format = "%h|%cd|%(trailers:key=Status,valueonly)|%(trailers:key=Time,valueonly)|%s";

    let output = Command::new("git")
        .args([
            "log",
            "--reverse",
            "--date=format:%d.%m.%Y",
            &format!("--format={}", format),
        ])
        .output()
        .expect("no .git directory");

    let stdout = String::from_utf8_lossy(&output.stdout);

    for line in stdout.lines() {
        let parts: Vec<&str> = line.split('|').collect();

        if parts.len() >= 5 {
            let commit = Commit {
                hash: parts[0].to_string(),
                date: parts[1].to_string(),
                status: parts[2].trim().to_string(),
                time: parts[3].trim().to_string(),
                message: parts[4].to_string(),
            };

            println!(
                "{} : {} : {} : {}",
                commit.date, commit.status, commit.time, commit.message
            );
        }
    }
}
