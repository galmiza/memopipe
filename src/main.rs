use std::collections::HashMap;
use std::io::{self, prelude::*, BufReader, BufWriter};
use std::process::{Command, Stdio};
use std::time::Instant;

fn main() -> io::Result<()> {
    // collect CLI args (skip program name)
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: memopipe [-q] <executable> [args...]");
        std::process::exit(1);
    }

    // detect optional quiet flag
    let quiet = args[0] == "-q" || args[0] == "--quiet";
    if quiet { args.remove(0); }

    // spawn child process with piped stdin/stdout
    let mut child = Command::new(&args[0])
        .args(&args[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;

    // wrap pipes with buffering for efficiency
    let mut child_stdin = BufWriter::new(child.stdin.take().unwrap());
    let mut child_stdout = BufReader::new(child.stdout.take().unwrap());

    let mut cache: HashMap<String, String> = HashMap::new();
    let (mut hits, mut total) = (0usize, 0usize);
    let start = Instant::now();

    // read input line by line from our stdin
    for line in io::stdin().lines() {
        let input = line? + "\n"; // keep newline (protocol matters)
        total += 1;

        // fast path: check cache
        if let Some(output) = cache.get(&input) {
            hits += 1;
            print!("{}", output);
        } else {
            child_stdin.write_all(input.as_bytes())?; // miss: send to child process
            child_stdin.flush()?; // ensure child receives input

            let mut output = String::new();
            child_stdout.read_line(&mut output)?;
            cache.insert(input.clone(), output.clone()); // store in cache
            print!("{}", output);
        }

        io::stdout().flush()?; // flush for streaming behavior
    }

    // print stats to stderr (keeps stdout clean)
    if !quiet {
        let mem: usize = cache.iter().map(|(k, v)| k.len() + v.len()).sum();
        eprintln!(
            "{}/{} hits ({:.1}%) | {} unique | ~{}b | {:.2?}",
            hits,
            total,
            (hits as f64 / total.max(1) as f64) * 100.0,
            cache.len(),
            mem,
            start.elapsed()
        );
    }

    // try to cleanly terminate child (ignore errors if already exited)
    let _ = child.kill();
    let _ = child.wait();

    Ok(())
}
